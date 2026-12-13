//! Transport wiring and backend selection for the `oxysol-mcp` stdio server.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use rmcp::serve_server;
use rmcp::service::QuitReason;
use rmcp::transport::{IntoTransport, stdio};
use serde_json::Value;
use tempfile::TempDir;
use tokio::runtime::Builder;
use tokio::sync::Notify;
use tokio::task::LocalSet;

use crate::BridgeHandler;
use crate::build::{
    BUILD_WAIT_LIMIT, CargoBuilder, GAME_TARGET_SUBDIR, GameBuilder, OFFERED_FILE_NAME,
};
use crate::error::McpError;
use crate::managed::{ManagedConfig, ManagedSession};
use crate::offered::{OfferedNames, read_offered};
use crate::process::{ChildGameLauncher, GAME_RESPONSE_TIMEOUT, GameLauncher};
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

    pub(crate) async fn handle_step(&self, commands: Vec<Value>) -> Vec<Value> {
        match self {
            Self::Direct(handler) => {
                let mut guard = handler.borrow_mut();
                let mut responses = Vec::with_capacity(commands.len());
                for command in commands {
                    let response = guard.handle(command);
                    let ok = response.get("ok").and_then(Value::as_bool).unwrap_or(false);
                    responses.push(response);
                    if !ok {
                        break;
                    }
                }
                responses
            }
            Self::Managed(session) => session.handle_step(commands).await,
        }
    }

    pub(crate) async fn shutdown(&self) {
        if let Self::Managed(session) = self {
            session.shutdown().await;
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

/// Runs the standalone MCP stdio server against the repository at `repo_root`.
pub fn serve_repo_stdio(repo_root: PathBuf) -> Result<(), McpError> {
    let target_dir = repo_root.join(GAME_TARGET_SUBDIR);
    let offered_path = target_dir.join(OFFERED_FILE_NAME);
    let initial_offered = load_initial_offered(&offered_path);
    let builder: Arc<dyn GameBuilder> = Arc::new(CargoBuilder::new(repo_root, target_dir));
    let launcher: Box<dyn GameLauncher> = Box::new(ChildGameLauncher::new());
    let session = Rc::new(ManagedSession::new(
        builder,
        launcher,
        ManagedConfig {
            offered_path,
            wait_limit: BUILD_WAIT_LIMIT,
            response_timeout: GAME_RESPONSE_TIMEOUT,
        },
        initial_offered,
    ));
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(McpError::Runtime)?;
    let local = LocalSet::new();
    let result = local.block_on(&runtime, serve_managed_transport(session, stdio()));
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
    session.start_initial_build();
    let stop_watcher = Rc::new(Notify::new());
    let watcher = tokio::task::spawn_local(
        Rc::clone(&session).watch_builds_for_describe(Rc::clone(&stop_watcher)),
    );
    let offered = session.shared_offered();
    let result = serve_backend_transport(Backend::Managed(session), offered, transport).await;
    stop_watcher.notify_one();
    if let Err(err) = watcher.await {
        eprintln!("oxysol-mcp: describe watcher ended with error: {err}");
    }
    result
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
    backend.shutdown().await;
    outcome.and(remove_screenshot_folder(&folder))
}

pub(crate) fn load_initial_offered(path: &Path) -> Option<OfferedNames> {
    match read_offered(path) {
        Ok(offered) => offered,
        Err(err) => {
            eprintln!("oxysol-mcp: {err}; using plain tool arguments");
            None
        }
    }
}

fn remove_screenshot_folder(slot: &Rc<RefCell<Option<TempDir>>>) -> Result<(), McpError> {
    let folder = slot.borrow_mut().take();
    match folder {
        None => Ok(()),
        Some(dir) => dir.close().map_err(McpError::ScreenshotCleanup),
    }
}
