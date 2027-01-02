//! Transport wiring for the standalone `oxysol-mcp` stdio server.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use rmcp::serve_server;
use rmcp::service::QuitReason;
use rmcp::transport::{IntoTransport, stdio};
use tempfile::TempDir;
use tokio::runtime::Builder;
use tokio::sync::Notify;
use tokio::task::LocalSet;

use crate::build::{
    BUILD_WAIT_LIMIT, CargoBuilder, GAME_TARGET_SUBDIR, GameBuilder, OFFERED_FILE_NAME,
};
use crate::error::McpError;
use crate::managed::{ManagedConfig, ManagedSession};
use crate::offered::{OfferedNames, read_offered};
use crate::process::{ChildGameLauncher, GAME_RESPONSE_TIMEOUT, GameLauncher};
use crate::server::OxysolServer;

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

/// Runs the standalone MCP stdio server against the repository at `repo_root`.
pub fn serve_repo_stdio(repo_root: PathBuf) -> Result<(), McpError> {
    let target_dir = repo_root.join(GAME_TARGET_SUBDIR);
    let offered_path = target_dir.join(OFFERED_FILE_NAME);
    let initial_offered = load_initial_offered(&offered_path);
    let builder: Arc<dyn GameBuilder> = Arc::new(CargoBuilder::new(repo_root.clone(), target_dir));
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
    let result = local.block_on(
        &runtime,
        serve_managed_transport(session, repo_root, stdio()),
    );
    runtime.shutdown_background();
    result
}

/// Serves the `oxysol-mcp` tools over `transport` until the server ends, keeping the offered
/// names of the session's latest `describe` in the `new_game` schema.
pub(crate) async fn serve_managed_transport<T, E, A>(
    session: Rc<ManagedSession>,
    repo_root: PathBuf,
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
    let shutdown = Rc::new(Notify::new());
    let server = OxysolServer::new(
        Rc::clone(&session),
        Rc::clone(&shutdown),
        offered,
        repo_root,
    )?;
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
    session.shutdown().await;
    stop_watcher.notify_one();
    if let Err(err) = watcher.await {
        eprintln!("oxysol-mcp: describe watcher ended with error: {err}");
    }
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
