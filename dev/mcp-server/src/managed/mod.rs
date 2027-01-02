//! Orchestration tying background builds, the running game process and `offered.json` together.

mod responses;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::{Mutex, Notify};

use crate::build::{
    BinaryStamp, BuildCoordinator, BuildRevision, BuildWait, BuiltGame, GameBuilder,
};
use crate::error::describe_error;
use crate::offered::{OfferedNames, parse_describe_response, write_offered};
use crate::process::{GAME_QUIT_TIMEOUT, GameLauncher, ProcessError, RunningGame};
use crate::tools::{describe_command, quit_command};

use responses::{
    ActiveGame, GameSlot, attach_build_field, build_failed_error, building_error, dead_game_error,
    error_json, quit_without_state, response_is_ok, take_running,
};

/// Configuration for [`ManagedSession`].
#[derive(Debug, Clone)]
pub(crate) struct ManagedConfig {
    pub offered_path: PathBuf,
    pub wait_limit: Duration,
    pub response_timeout: Duration,
}

/// Manages the background game build and the active `--dev-bridge` game child for the standalone
/// MCP server.
pub(crate) struct ManagedSession {
    builds: BuildCoordinator,
    launcher: Box<dyn GameLauncher>,
    offered_path: PathBuf,
    response_timeout: Duration,
    offered: Rc<RefCell<Option<OfferedNames>>>,
    described_build: Cell<u64>,
    new_game: Mutex<()>,
    slot: Mutex<GameSlot>,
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
            response_timeout: config.response_timeout,
            offered: Rc::new(RefCell::new(initial_offered)),
            described_build: Cell::new(0),
            new_game: Mutex::new(()),
            slot: Mutex::new(GameSlot::NotStarted),
        }
    }

    /// Live offered names shared with the MCP server so a later `tools/list` on the same
    /// connection reflects the latest `describe` result.
    pub(crate) fn shared_offered(&self) -> Rc<RefCell<Option<OfferedNames>>> {
        Rc::clone(&self.offered)
    }

    /// Returns cached or freshly described names without blocking on an in-flight build.
    pub(crate) async fn offered_names(&self) -> Result<OfferedNames, Value> {
        if let Some(offered) = self.offered.borrow().clone() {
            return Ok(offered);
        }
        match self.builds.current_status() {
            Some(BuildWait::Building { elapsed }) => Err(building_error(elapsed)),
            Some(BuildWait::Failed(message)) => Err(build_failed_error(&message, false)),
            Some(BuildWait::Ready { .. }) => {
                self.describe_latest_if_idle().await;
                self.offered.borrow().clone().ok_or_else(|| {
                    error_json(
                        "the game is built, but its offered names are not ready yet; call list_names again",
                    )
                })
            }
            None => Err(error_json(
                "no offered names are available yet; call list_names again once the build completes",
            )),
        }
    }

    /// Starts the initial background build without blocking MCP startup.
    pub(crate) fn start_initial_build(&self) {
        self.builds.start_background();
    }

    /// Watches completed builds and runs `describe` on any build that finished outside `new_game`
    /// (such as the initial startup build before the first `new_game`).
    pub(crate) async fn watch_builds_for_describe(self: Rc<Self>, stop: Rc<Notify>) {
        let mut rx = self.builds.subscribe();
        loop {
            tokio::select! {
                () = stop.notified() => break,
                () = self.describe_latest_if_idle() => {}
            }
            tokio::select! {
                () = stop.notified() => break,
                changed = rx.changed() => {
                    if changed.is_err() {
                        break;
                    }
                }
            }
        }
    }

    /// Executes one non-batch bridge command against the managed game.
    pub(crate) async fn handle(&self, command: Value) -> Value {
        match command.get("cmd").and_then(Value::as_str) {
            Some("start") => self.handle_new_game(command).await,
            Some("quit") => self.handle_quit().await,
            _ => self
                .handle_step(vec![command])
                .await
                .into_iter()
                .next()
                .unwrap_or_else(|| error_json("empty bridge command batch")),
        }
    }

    /// Executes a `step` batch atomically against the running game so no other tool call can
    /// interleave between actions; never waits on a build when a game is already running.
    pub(crate) async fn handle_step(&self, commands: Vec<Value>) -> Vec<Value> {
        let mut slot = self.slot.lock().await;
        match &mut *slot {
            GameSlot::Running(active) if active.game.is_alive() => {
                self.run_step_on_active(&mut slot, commands).await
            }
            GameSlot::Running(_) => {
                let detail = "game process exited unexpectedly".to_owned();
                *slot = GameSlot::Dead(detail.clone());
                vec![dead_game_error(&detail)]
            }
            GameSlot::Dead(reason) => vec![dead_game_error(reason)],
            GameSlot::NotStarted => {
                drop(slot);
                vec![self.explain_unstarted().await]
            }
        }
    }

    /// Stops any running game process on server exit or EOF; never stops an in-flight build.
    pub(crate) async fn shutdown(&self) {
        let old = {
            let mut slot = self.slot.lock().await;
            take_running(&mut slot)
        };
        if let Some(mut active) = old {
            active.game.shutdown().await;
        }
    }

    async fn run_step_on_active(&self, slot: &mut GameSlot, commands: Vec<Value>) -> Vec<Value> {
        let mut responses = Vec::with_capacity(commands.len());
        for command in commands {
            let GameSlot::Running(active) = slot else {
                break;
            };
            match active.game.request(command, self.response_timeout).await {
                Ok(response) => {
                    let ok = response_is_ok(&response);
                    responses.push(response);
                    if !ok {
                        break;
                    }
                }
                Err(err) => {
                    let detail = describe_error(&err);
                    *slot = GameSlot::Dead(detail.clone());
                    responses.push(dead_game_error(&detail));
                    break;
                }
            }
        }
        responses
    }

    async fn describe_latest_if_idle(&self) {
        if self.new_game.try_lock().is_err() {
            return;
        }
        let Some((id, built)) = self.builds.latest_built() else {
            return;
        };
        if id <= self.described_build.get() {
            return;
        }
        self.described_build.set(id);
        let mut game = match self.launcher.launch(built.binary).await {
            Ok(game) => game,
            Err(err) => {
                eprintln!(
                    "oxysol-mcp: cannot launch game for describe: {}",
                    describe_error(&err)
                );
                return;
            }
        };
        self.refresh_offered(&mut *game, id).await;
        game.shutdown().await;
    }

    async fn explain_unstarted(&self) -> Value {
        match self.builds.wait_current().await {
            BuildWait::Building { elapsed } => building_error(elapsed),
            BuildWait::Failed(message) => build_failed_error(&message, false),
            BuildWait::Ready { .. } => {
                error_json("no game has been started yet; call new_game to start one")
            }
        }
    }

    async fn handle_new_game(&self, command: Value) -> Value {
        let Ok(_only_one) = self.new_game.try_lock() else {
            return error_json("another new_game is still running; call this tool again");
        };
        let (id, built) = match self.builds.rebuild_for_new_game().await {
            BuildWait::Ready { id, built } => (id, built),
            BuildWait::Building { elapsed } => return building_error(elapsed),
            BuildWait::Failed(message) => {
                return build_failed_error(&message, self.has_running_game().await);
            }
        };
        self.described_build.set(id.max(self.described_build.get()));
        if self.can_reuse_running(&built.stamp).await {
            return self.restart_in_place(built.revision, command).await;
        }
        self.start_fresh_process(id, built, command).await
    }

    async fn can_reuse_running(&self, stamp: &BinaryStamp) -> bool {
        let slot = self.slot.lock().await;
        matches!(
            &*slot,
            GameSlot::Running(active) if active.game.is_alive() && active.stamp == *stamp
        )
    }

    async fn restart_in_place(&self, revision: Option<BuildRevision>, command: Value) -> Value {
        let mut slot = self.slot.lock().await;
        let GameSlot::Running(active) = &mut *slot else {
            drop(slot);
            return error_json("running game ended before restart; call new_game again");
        };
        match active.game.request(command, self.response_timeout).await {
            Ok(mut response) => {
                attach_build_field(&mut response, revision.as_ref());
                response
            }
            Err(err) => {
                let detail = describe_error(&err);
                *slot = GameSlot::Dead(detail.clone());
                dead_game_error(&detail)
            }
        }
    }

    async fn start_fresh_process(&self, id: u64, built: BuiltGame, command: Value) -> Value {
        let mut fresh = match self.launcher.launch(built.binary).await {
            Ok(game) => game,
            Err(err) => return self.fail_keeping_old(err, "cannot start new game").await,
        };
        self.refresh_offered(&mut *fresh, id).await;
        let response = match fresh.request(command, self.response_timeout).await {
            Ok(response) => response,
            Err(err) => {
                fresh.shutdown().await;
                return self.fail_keeping_old(err, "new game failed to start").await;
            }
        };
        if !response_is_ok(&response) {
            fresh.shutdown().await;
            let mut refused = response;
            attach_build_field(&mut refused, built.revision.as_ref());
            return refused;
        }
        let old = {
            let mut slot = self.slot.lock().await;
            let previous = take_running(&mut slot);
            *slot = GameSlot::Running(ActiveGame {
                game: fresh,
                stamp: built.stamp,
            });
            previous
        };
        if let Some(mut old_game) = old {
            old_game.game.shutdown().await;
        }
        let mut accepted = response;
        attach_build_field(&mut accepted, built.revision.as_ref());
        accepted
    }

    async fn fail_keeping_old(&self, err: ProcessError, context: &str) -> Value {
        let detail = describe_error(&err);
        let mut slot = self.slot.lock().await;
        if matches!(&*slot, GameSlot::Running(active) if active.game.is_alive()) {
            return error_json(&format!("{context}; the running game was kept: {detail}"));
        }
        *slot = GameSlot::Dead(detail.clone());
        error_json(&format!("{context}: {detail}"))
    }

    async fn handle_quit(&self) -> Value {
        let active = {
            let mut slot = self.slot.lock().await;
            take_running(&mut slot)
        };
        let Some(mut active) = active else {
            return quit_without_state(&[]);
        };
        let response = match active.game.request(quit_command(), GAME_QUIT_TIMEOUT).await {
            Ok(response) if response_is_ok(&response) => response,
            Ok(_) | Err(_) => quit_without_state(&["the game gave no final state and was stopped"]),
        };
        active.game.shutdown().await;
        response
    }

    /// Asks `game`, the program of build `id`, for its names; those of an older build are dropped.
    async fn refresh_offered(&self, game: &mut dyn RunningGame, id: u64) {
        let response = match game
            .request(describe_command(), self.response_timeout)
            .await
        {
            Ok(response) => response,
            Err(err) => {
                eprintln!("oxysol-mcp: describe failed: {}", describe_error(&err));
                return;
            }
        };
        if id < self.described_build.get() {
            return;
        }
        match parse_describe_response(&response) {
            Ok(offered) => {
                *self.offered.borrow_mut() = Some(offered.clone());
                if let Err(err) = write_offered(&self.offered_path, &offered) {
                    eprintln!("oxysol-mcp: {}", describe_error(&err));
                }
            }
            Err(err) => eprintln!("oxysol-mcp: {}", describe_error(&err)),
        }
    }

    async fn has_running_game(&self) -> bool {
        let slot = self.slot.lock().await;
        matches!(&*slot, GameSlot::Running(active) if active.game.is_alive())
    }
}
