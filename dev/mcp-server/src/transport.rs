//! Transport wiring and backend selection for the `oxysol-mcp` stdio server.

use std::cell::RefCell;
use std::rc::Rc;

use rmcp::serve_server;
use rmcp::service::QuitReason;
use rmcp::transport::{IntoTransport, stdio};
use serde_json::Value;
use tempfile::TempDir;
use tokio::runtime::Builder;
use tokio::sync::Notify;
use tokio::task::LocalSet;

use crate::BridgeHandler;
use crate::error::McpError;
use crate::managed::ManagedSession;
use crate::offered::OfferedNames;
use crate::server::OxysolServer;

/// Dispatches bridge commands either to an in-process handler (`--dev-mcp`) or to a managed child
/// process (`oxysol-mcp`).
#[derive(Clone)]
pub(crate) enum Backend {
    Direct(Rc<RefCell<dyn BridgeHandler>>),
    Managed(Rc<ManagedSession>),
}

impl Backend {
    pub(crate) async fn handle(&self, command: Value) -> Value {
        match self {
            Self::Direct(handler) => handler.borrow_mut().handle(command),
            Self::Managed(session) => session.handle(command).await,
        }
    }

    pub(crate) fn shutdown(&self) {
        if let Self::Managed(session) = self {
            session.shutdown();
        }
    }
}

/// Maps how `running.waiting()` ended to the server outcome: a clean close or cancellation is
/// success; a failed server task is a typed error.
pub(crate) fn serve_outcome(
    reason: Result<QuitReason, tokio::task::JoinError>,
) -> Result<(), McpError> {
    match reason {
        Ok(QuitReason::JoinError(err)) => Err(McpError::Task(err)),
        Ok(_) => Ok(()),
        Err(err) => Err(McpError::Task(err)),
    }
}

/// Runs the MCP server over `stdin` and `stdout` until `quit` or end of input, listing `offered`
/// as suggestions in the `new_game` tool descriptions.
pub fn serve_stdio<H>(handler: H, offered: OfferedNames) -> Result<(), McpError>
where
    H: BridgeHandler + 'static,
{
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(McpError::Runtime)?;
    let local = LocalSet::new();
    let result = local.block_on(&runtime, serve_transport(handler, offered, stdio()));
    runtime.shutdown_background();
    result
}

pub(crate) async fn serve_transport<H, T, E, A>(
    handler: H,
    offered: OfferedNames,
    transport: T,
) -> Result<(), McpError>
where
    H: BridgeHandler + 'static,
    T: IntoTransport<rmcp::RoleServer, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    serve_backend_transport(
        Backend::Direct(Rc::new(RefCell::new(handler))),
        Rc::new(RefCell::new(Some(offered))),
        transport,
    )
    .await
}

pub(crate) async fn serve_managed_transport<T, E, A>(
    session: Rc<ManagedSession>,
    transport: T,
) -> Result<(), McpError>
where
    T: IntoTransport<rmcp::RoleServer, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    let offered = session.shared_offered();
    serve_backend_transport(Backend::Managed(session), offered, transport).await
}

async fn serve_backend_transport<T, E, A>(
    backend: Backend,
    offered: Rc<RefCell<Option<OfferedNames>>>,
    transport: T,
) -> Result<(), McpError>
where
    T: IntoTransport<rmcp::RoleServer, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    let shutdown = Rc::new(Notify::new());
    let server = OxysolServer::new(backend.clone(), Rc::clone(&shutdown), offered)?;
    let folder = server.shared_screenshot_folder();
    let running = serve_server(server, transport)
        .await
        .map_err(|err| McpError::Initialize(Box::new(err)))?;
    let cancel = running.cancellation_token();
    tokio::task::spawn_local(async move {
        shutdown.notified().await;
        cancel.cancel();
    });
    let outcome = serve_outcome(running.waiting().await);
    backend.shutdown();
    outcome.and(remove_screenshot_folder(&folder))
}

fn remove_screenshot_folder(slot: &Rc<RefCell<Option<TempDir>>>) -> Result<(), McpError> {
    let folder = slot.borrow_mut().take();
    match folder {
        None => Ok(()),
        Some(dir) => dir.close().map_err(McpError::ScreenshotCleanup),
    }
}
