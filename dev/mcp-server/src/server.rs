//! `rmcp` server implementation wired to an injected [`BridgeHandler`].

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::transport::{IntoTransport, stdio};
use rmcp::{ServerHandler, serve_server, tool, tool_handler, tool_router};
use serde_json::{Value, json};
use tokio::runtime::Builder;
use tokio::sync::Notify;
use tokio::task::LocalSet;

use crate::BridgeHandler;
use crate::error::McpError;
use crate::tools::{
    CaptureScreenshotArgs, GetLogsArgs, MAX_STEP_ACTIONS, NewGameArgs, StepArgs, quit_command,
};

const SERVER_NAME: &str = "oxysol-mcp";

/// How many bridge responses the `get_logs` ring buffer keeps.
const LOG_CAPACITY: usize = 200;

/// How many log entries `get_logs` returns when `tail` is not named.
const DEFAULT_LOG_TAIL: usize = 50;

/// The MIME type of a captured PNG.
const PNG_MIME_TYPE: &str = "image/png";

/// The only screenshot format the tool supports.
const PNG_FORMAT: &str = "png";

#[derive(Clone)]
pub(crate) struct OxysolServer {
    handler: Rc<RefCell<dyn BridgeHandler>>,
    shutdown: Rc<Notify>,
    logs: Rc<RefCell<VecDeque<Value>>>,
    screenshots: Rc<Cell<usize>>,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl OxysolServer {
    pub(crate) fn new(handler: Rc<RefCell<dyn BridgeHandler>>, shutdown: Rc<Notify>) -> Self {
        Self {
            handler,
            shutdown,
            logs: Rc::new(RefCell::new(VecDeque::new())),
            screenshots: Rc::new(Cell::new(0)),
            tool_router: Self::tool_router(),
        }
    }

    fn call_bridge_value(&self, command: Value) -> Value {
        let response = self.handler.borrow_mut().handle(command);
        self.record_log(&response);
        response
    }

    fn call_bridge(&self, command: Value) -> CallToolResult {
        bridge_result(self.call_bridge_value(command))
    }

    fn record_log(&self, response: &Value) {
        let entry = json!({
            "frame_id": response.get("frame_id").cloned().unwrap_or(Value::Null),
            "error": response.get("error").cloned().unwrap_or(Value::Null),
            "events": response.get("events").cloned().unwrap_or_else(|| json!([])),
            "warnings": response.get("warnings").cloned().unwrap_or_else(|| json!([])),
        });
        let mut logs = self.logs.borrow_mut();
        logs.push_back(entry);
        while logs.len() > LOG_CAPACITY {
            logs.pop_front();
        }
    }

    #[tool(
        name = "new_game",
        description = "Start or restart the headless oXySol session (main menu or a dealt solitaire game) and return the initial state and text frame."
    )]
    fn new_game(&self, Parameters(args): Parameters<NewGameArgs>) -> CallToolResult {
        self.call_bridge(args.into_bridge_command())
    }

    #[tool(
        name = "step",
        description = "Run one action or a short batch of actions (key, mouse, resize, tick) on the session, in order, and return the latest state and warnings (and, when include_text is set, the text frame of the last action). Stops at the first failed action and reports its index."
    )]
    fn step(&self, Parameters(args): Parameters<StepArgs>) -> CallToolResult {
        if args.actions.is_empty() {
            return CallToolResult::structured_error(error_response(
                "step requires at least one action",
            ));
        }
        if args.actions.len() > MAX_STEP_ACTIONS {
            return CallToolResult::structured_error(error_response(&format!(
                "step accepts at most {MAX_STEP_ACTIONS} actions, got {}",
                args.actions.len()
            )));
        }
        let include_text = args.include_text.unwrap_or(false);
        let last_index = args.actions.len() - 1;
        let mut latest = Value::Null;
        for (index, action) in args.actions.into_iter().enumerate() {
            let is_last = index == last_index;
            let response =
                self.call_bridge_value(action.into_bridge_command(is_last, include_text));
            if !response_is_ok(&response) {
                let mut failed = response;
                if let Some(object) = failed.as_object_mut() {
                    object.insert("failed_action_index".to_owned(), Value::from(index));
                }
                return CallToolResult::structured_error(failed);
            }
            latest = response;
        }
        bridge_result(latest)
    }

    #[tool(
        name = "capture_screenshot",
        description = "Capture the current frame as a PNG image (format \"png\" only): returns the PNG as MCP image content, the file path, and the state with its warnings."
    )]
    fn capture_screenshot(
        &self,
        Parameters(args): Parameters<CaptureScreenshotArgs>,
    ) -> CallToolResult {
        let format = args.format.as_deref().unwrap_or(PNG_FORMAT);
        if !format.eq_ignore_ascii_case(PNG_FORMAT) {
            return CallToolResult::structured_error(error_response(&format!(
                "capture_screenshot supports only \"{PNG_FORMAT}\", got \"{format}\""
            )));
        }
        let Some(png_path) = self.next_screenshot_path() else {
            return CallToolResult::structured_error(error_response(
                "cannot create the screenshot folder in the temp directory",
            ));
        };
        let png_path_text = png_path.to_string_lossy().into_owned();
        let response = self.call_bridge_value(args.into_bridge_command(png_path_text));
        if !response_is_ok(&response) {
            return CallToolResult::structured_error(response);
        }
        let written = response
            .get("images")
            .and_then(Value::as_array)
            .and_then(|images| images.first())
            .and_then(|image| image.get("path"))
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .unwrap_or(png_path);
        let png_bytes = match std::fs::read(&written) {
            Ok(bytes) => bytes,
            Err(err) => {
                return CallToolResult::structured_error(error_response(&format!(
                    "cannot read the captured PNG at {}: {err}",
                    written.display()
                )));
            }
        };
        let mut result = CallToolResult::structured(response);
        result.content.push(ContentBlock::image(
            BASE64_STANDARD.encode(png_bytes),
            PNG_MIME_TYPE,
        ));
        result
    }

    #[tool(
        name = "get_logs",
        description = "Return the last tail bridge responses recorded by this server (frame_id, events, warnings, error); with warnings_only, only responses that carried warnings. These are bridge responses, not --dev-log file lines."
    )]
    fn get_logs(&self, Parameters(args): Parameters<GetLogsArgs>) -> CallToolResult {
        let warnings_only = args.warnings_only.unwrap_or(false);
        let logs = self.logs.borrow();
        let mut entries: Vec<Value> = logs
            .iter()
            .filter(|entry| {
                !warnings_only
                    || entry
                        .get("warnings")
                        .and_then(Value::as_array)
                        .is_some_and(|warnings| !warnings.is_empty())
            })
            .cloned()
            .collect();
        let tail = args.tail.unwrap_or(DEFAULT_LOG_TAIL);
        let skip = entries.len().saturating_sub(tail);
        entries.drain(..skip);
        let count = entries.len();
        CallToolResult::structured(json!({
            "ok": true,
            "frame_id": entries.last().and_then(|e| e.get("frame_id")).cloned().unwrap_or(Value::Null),
            "count": count,
            "logs": entries,
            "events": [],
            "warnings": [],
        }))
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

    fn next_screenshot_path(&self) -> Option<PathBuf> {
        let folder = std::env::temp_dir().join(format!("oxysol-mcp-{}", std::process::id()));
        std::fs::create_dir_all(&folder).ok()?;
        let number = self.screenshots.get() + 1;
        self.screenshots.set(number);
        Some(folder.join(format!("screenshot-{number}.png")))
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
    if response_is_ok(&response) {
        CallToolResult::structured(response)
    } else {
        CallToolResult::structured_error(response)
    }
}

fn response_is_ok(response: &Value) -> bool {
    response.get("ok").and_then(Value::as_bool).unwrap_or(false)
}

fn error_response(message: &str) -> Value {
    json!({
        "frame_id": Value::Null,
        "ok": false,
        "error": message,
        "events": [],
        "warnings": [],
    })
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
