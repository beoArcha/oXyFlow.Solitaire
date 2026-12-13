//! Orchestration tying background builds, the running game process and `offered.json` together.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use rmcp::transport::stdio;
use serde_json::{Value, json};
use tokio::runtime::Builder;
use tokio::task::LocalSet;

use crate::build::{
    BUILD_WAIT_LIMIT, BinaryStamp, BuildCoordinator, BuildRevision, BuildWait, BuiltGame,
    CargoBuilder, GAME_TARGET_SUBDIR, GameBuilder, OFFERED_FILE_NAME,
};
use crate::error::McpError;
use crate::offered::{OfferedNames, parse_describe_response, read_offered, write_offered};
use crate::process::{ChildGameLauncher, GameLauncher, RunningGame};
use crate::tools::describe_command;
use crate::transport::serve_managed_transport;

/// Configuration for [`ManagedSession`].
#[derive(Debug, Clone)]
pub(crate) struct ManagedConfig {
    pub offered_path: PathBuf,
    pub wait_limit: Duration,
}

struct ActiveGame {
    game: Box<dyn RunningGame>,
    stamp: BinaryStamp,
    revision: Option<BuildRevision>,
}

enum GameSlot {
    NotStarted,
    Running(ActiveGame),
    Dead(String),
}

/// Manages the background game build and the active `--dev-bridge` game child for the standalone
/// MCP server.
pub(crate) struct ManagedSession {
    builds: BuildCoordinator,
    launcher: Box<dyn GameLauncher>,
    offered_path: PathBuf,
    offered: Rc<RefCell<Option<OfferedNames>>>,
    slot: RefCell<GameSlot>,
}

impl ManagedSession {
    pub(crate) fn new(
        builder: Arc<dyn GameBuilder>,
        launcher: Box<dyn GameLauncher>,
        config: ManagedConfig,
        initial_offered: Option<OfferedNames>,
    ) -> Self {
        Self {
            builds: BuildCoordinator::new(builder, config.wait_limit),
            launcher,
            offered_path: config.offered_path,
            offered: Rc::new(RefCell::new(initial_offered)),
            slot: RefCell::new(GameSlot::NotStarted),
        }
    }

    /// Live offered names shared with the MCP server so a later `tools/list` on the same
    /// connection reflects the latest `describe` result.
    pub(crate) fn shared_offered(&self) -> Rc<RefCell<Option<OfferedNames>>> {
        Rc::clone(&self.offered)
    }

    /// Starts the initial background build without blocking MCP startup.
    pub(crate) fn start_initial_build(&self) {
        self.builds.start_background();
    }

    /// Executes one bridge command against the managed game, awaiting the build when needed.
    pub(crate) async fn handle(&self, command: Value) -> Value {
        match command.get("cmd").and_then(Value::as_str) {
            Some("start") => self.handle_new_game(command).await,
            Some("quit") => self.handle_quit(),
            _ => self.handle_regular(command).await,
        }
    }

    /// Stops any running game process; never stops an in-flight build.
    pub(crate) fn shutdown(&self) {
        if let GameSlot::Running(mut active) = self.slot.replace(GameSlot::NotStarted) {
            active.game.shutdown();
        }
    }

    async fn handle_new_game(&self, command: Value) -> Value {
        match self.builds.rebuild_for_new_game().await {
            BuildWait::Ready(built) => self.start_with_built(built, command),
            BuildWait::Building { elapsed } => building_error(elapsed),
            BuildWait::Failed(message) => error_json(&message),
        }
    }

    async fn handle_regular(&self, command: Value) -> Value {
        match self.builds.wait_current().await {
            BuildWait::Ready(built) => self.forward_with_built(built, command),
            BuildWait::Building { elapsed } => building_error(elapsed),
            BuildWait::Failed(message) => error_json(&message),
        }
    }

    fn handle_quit(&self) -> Value {
        self.shutdown();
        json!({
            "frame_id": Value::Null,
            "ok": true,
            "events": [{ "kind": "quit" }],
            "warnings": [],
        })
    }

    fn start_with_built(&self, built: BuiltGame, command: Value) -> Value {
        let mut slot = self.slot.borrow_mut();
        let reuse = matches!(
            &*slot,
            GameSlot::Running(active) if active.game.is_alive() && active.stamp == built.stamp
        );
        if !reuse {
            match self.launcher.launch(&built.binary) {
                Ok(mut game) => {
                    self.refresh_offered(&mut *game);
                    *slot = GameSlot::Running(ActiveGame {
                        game,
                        stamp: built.stamp,
                        revision: built.revision,
                    });
                }
                Err(err) => {
                    *slot = GameSlot::Dead(err.to_string());
                    return error_json(&err.to_string());
                }
            }
        }
        if let GameSlot::Running(active) = &mut *slot {
            let mut response = active.game.handle(command);
            attach_build_field(&mut response, active.revision.as_ref());
            return response;
        }
        error_json("no game process is running")
    }

    fn forward_with_built(&self, _built: BuiltGame, command: Value) -> Value {
        match &mut *self.slot.borrow_mut() {
            GameSlot::Running(active) => active.game.handle(command),
            GameSlot::Dead(reason) => error_json(reason),
            GameSlot::NotStarted => error_json("no game has been started yet"),
        }
    }

    fn refresh_offered(&self, game: &mut dyn RunningGame) {
        let response = game.handle(describe_command());
        match parse_describe_response(&response) {
            Ok(offered) => {
                *self.offered.borrow_mut() = Some(offered.clone());
                if let Err(err) = write_offered(&self.offered_path, &offered) {
                    eprintln!("oxysol-mcp: {err}");
                }
            }
            Err(err) => {
                eprintln!("oxysol-mcp: {err}");
            }
        }
    }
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
        },
        initial_offered,
    ));
    session.start_initial_build();
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(McpError::Runtime)?;
    let local = LocalSet::new();
    let result = local.block_on(&runtime, serve_managed_transport(session, stdio()));
    runtime.shutdown_background();
    result
}

fn load_initial_offered(path: &Path) -> Option<OfferedNames> {
    match read_offered(path) {
        Ok(offered) => offered,
        Err(err) => {
            eprintln!("oxysol-mcp: {err}; using plain tool arguments");
            None
        }
    }
}

fn building_error(elapsed: Duration) -> Value {
    error_json(&format!(
        "the game is being built ({} s so far); call this tool again",
        elapsed.as_secs()
    ))
}

fn attach_build_field(response: &mut Value, revision: Option<&BuildRevision>) {
    if let Some(object) = response.as_object_mut() {
        let value = revision
            .and_then(|info| serde_json::to_value(info).ok())
            .unwrap_or(Value::Null);
        object.insert("build".to_owned(), value);
    }
}

fn error_json(message: &str) -> Value {
    json!({
        "frame_id": Value::Null,
        "ok": false,
        "error": message,
        "events": [],
        "warnings": [],
    })
}
