//! `rmcp` server implementation wired to an injected [`BridgeHandler`].

use std::cell::RefCell;
use std::rc::Rc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, Implementation, ServerCapabilities, ServerConfig};
use rmcp::transport::{IntoTransport, stdio};
use rmcp::{ServerHandler, serve_server, tool, tool_handler, tool_router};
use serde_json::Value;
use tokio::runtime::Builder;
use tokio::sync::Notify;
use tokio::task::LocalSet;

use crate::BridgeHandler;
use crate::error::McpError;
use crate::tools::{NewGameArgs, quit_command};

const SERVER_NAME: &str = "oxysol-mcp";

#[derive(Clone)]
pub(crate) struct OxysolServer {
    handler: Rc<RefCell<dyn BridgeHandler>>,
    shutdown: Rc<Notify>,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl OxysolServer {
    pub(crate) fn new(handler: Rc<RefCell<dyn BridgeHandler>>, shutdown: Rc<Notify>) -> Self {
        Self {
            handler,
            shutdown,
            tool_router: Self::tool_router(),
        }
    }

    fn call_bridge(&self, command: Value) -> CallToolResult {
        let response = self.handler.borrow_mut().handle(command);
        bridge_result(response)
    }

    #[tool(
        name = "new_game",
        description = "Start or restart the headless oXySol session (main menu or a dealt solitaire game) and return the initial state and text frame."
    )]
    fn new_game(&self, Parameters(args): Parameters<NewGameArgs>) -> CallToolResult {
        self.call_bridge(args.into_bridge_command())
    }

    #[tool(
        name = "quit",
        description = "End the oXySol session cleanly and stop the MCP server."
    )]
    fn quit(&self) -> CallToolResult {
        let result = self.call_bridge(quit_command());
        self.shutdown.notify_one();
        result
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for OxysolServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(SERVER_NAME, env!("CARGO_PKG_VERSION")))
    }
}

fn bridge_result(response: Value) -> CallToolResult {
    let ok = response.get("ok").and_then(Value::as_bool).unwrap_or(false);
    if ok {
        CallToolResult::structured(response)
    } else {
        CallToolResult::structured_error(response)
    }
}

/// Runs the MCP server over `stdin` and `stdout` until `quit` or end of input.
pub fn serve_stdio<H>(handler: H) -> Result<(), McpError>
where
    H: BridgeHandler + 'static,
{
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(McpError::Runtime)?;
    let local = LocalSet::new();
    let result = local.block_on(&runtime, serve_transport(handler, stdio()));
    runtime.shutdown_background();
    result
}

pub(crate) async fn serve_transport<H, T, E, A>(handler: H, transport: T) -> Result<(), McpError>
where
    H: BridgeHandler + 'static,
    T: IntoTransport<rmcp::RoleServer, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    let shutdown = Rc::new(Notify::new());
    let server = OxysolServer::new(Rc::new(RefCell::new(handler)), Rc::clone(&shutdown));
    let running = serve_server(server, transport)
        .await
        .map_err(|err| McpError::Initialize(Box::new(err)))?;
    let cancel = running.cancellation_token();
    tokio::task::spawn_local(async move {
        shutdown.notified().await;
        cancel.cancel();
    });
    let _reason = running.waiting().await?;
    Ok(())
}
