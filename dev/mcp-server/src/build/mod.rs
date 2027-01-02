//! Background `cargo build` coordination for the standalone `oxysol-mcp` server.

mod cargo;

use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use thiserror::Error;
use tokio::sync::watch;
use tokio::time::Instant as TokioInstant;

pub(crate) use cargo::CargoBuilder;

/// Maximum time a tool call waits for an in-flight game build before asking the client to retry.
pub(crate) const BUILD_WAIT_LIMIT: Duration = Duration::from_secs(20);

/// Target directory under the repository root used for building the game binary.
pub(crate) const GAME_TARGET_SUBDIR: &str = "target/mcp";

/// File name under `target/mcp` that caches the last `describe` response.
pub(crate) const OFFERED_FILE_NAME: &str = "offered.json";

/// How many trailing lines of compiler `stderr` are kept in a failed build error.
pub(crate) const BUILD_STDERR_TAIL_LINES: usize = 40;

/// Errors returned by [`GameBuilder::build`].
#[derive(Debug, Error)]
pub(crate) enum BuildError {
    #[error("cannot prepare build directory {}", path.display())]
    PrepareDir {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot create build log file {}", path.display())]
    LogFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot start cargo build")]
    Spawn(#[source] io::Error),
    #[error("cannot wait for cargo build")]
    Wait(#[source] io::Error),
    #[error("{stderr_tail}")]
    Failed { stderr_tail: String },
    #[error("built game binary missing at {}", path.display())]
    MissingBinary {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// Git revision observed when a build started; `None` outside a git working tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct BuildRevision {
    /// Short commit hash (`git rev-parse --short HEAD`).
    pub commit: String,
    /// Whether the working tree had uncommitted changes when the build started.
    pub has_changes: bool,
}

/// Identity of a built game binary used to decide whether `new_game` must replace a running game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BinaryStamp {
    pub len: u64,
    pub modified_nanos: Option<u128>,
}

/// Output of one successful game build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BuiltGame {
    pub binary: PathBuf,
    pub stamp: BinaryStamp,
    pub revision: Option<BuildRevision>,
}

/// Result of waiting for a build within the server's wait limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BuildWait {
    Ready { id: u64, built: BuiltGame },
    Building { elapsed: Duration },
    Failed(String),
}

/// Builds the game binary on demand; tests inject a fake instead of invoking `cargo`.
pub(crate) trait GameBuilder: Send + Sync + 'static {
    /// Runs one build synchronously on a dedicated background thread and never kills an active
    /// compiler invocation.
    fn build(&self) -> Result<BuiltGame, BuildError>;
}

enum BuildPhase {
    Idle,
    Running {
        started: TokioInstant,
    },
    Finished {
        id: u64,
        result: Result<BuiltGame, String>,
    },
}

struct CoordinatorState {
    phase: BuildPhase,
    next_id: u64,
}

/// Single-flight background build runner shared by all MCP tool handlers.
///
/// Builds run on detached OS threads and are never killed, including when the server shuts down.
pub(crate) struct BuildCoordinator {
    builder: Arc<dyn GameBuilder>,
    wait_limit: Duration,
    state: Arc<Mutex<CoordinatorState>>,
    updates: Arc<watch::Sender<u64>>,
}

impl BuildCoordinator {
    pub(crate) fn new(builder: Arc<dyn GameBuilder>, wait_limit: Duration) -> Self {
        let (updates, _rx) = watch::channel(0_u64);
        Self {
            builder,
            wait_limit,
            state: Arc::new(Mutex::new(CoordinatorState {
                phase: BuildPhase::Idle,
                next_id: 1,
            })),
            updates: Arc::new(updates),
        }
    }

    /// Starts the initial background build if no build is currently running.
    pub(crate) fn start_background(&self) {
        self.spawn_if_idle();
    }

    /// Subscribes to build state transitions (start and completion).
    pub(crate) fn subscribe(&self) -> watch::Receiver<u64> {
        self.updates.subscribe()
    }

    /// Returns the most recently completed successful build, if the latest build succeeded.
    pub(crate) fn latest_built(&self) -> Option<(u64, BuiltGame)> {
        let guard = lock_recover(&self.state);
        match &guard.phase {
            BuildPhase::Finished {
                id,
                result: Ok(built),
            } => Some((*id, built.clone())),
            _ => None,
        }
    }

    /// Returns the current build state without waiting.
    pub(crate) fn current_status(&self) -> Option<BuildWait> {
        let guard = lock_recover(&self.state);
        match &guard.phase {
            BuildPhase::Idle => None,
            BuildPhase::Running { started } => Some(BuildWait::Building {
                elapsed: started.elapsed(),
            }),
            BuildPhase::Finished {
                id,
                result: Ok(built),
            } => Some(BuildWait::Ready {
                id: *id,
                built: built.clone(),
            }),
            BuildPhase::Finished {
                result: Err(message),
                ..
            } => Some(BuildWait::Failed(message.clone())),
        }
    }

    /// Waits up to `wait_limit` for the current build without starting a new one.
    pub(crate) async fn wait_current(&self) -> BuildWait {
        let deadline = TokioInstant::now() + self.wait_limit;
        self.wait_until_finished(deadline).await
    }

    /// Waits for any running build to finish, then runs one fresh build for `new_game`,
    /// bounded in total by `wait_limit`.
    pub(crate) async fn rebuild_for_new_game(&self) -> BuildWait {
        let deadline = TokioInstant::now() + self.wait_limit;
        let was_running = matches!(lock_recover(&self.state).phase, BuildPhase::Running { .. });
        if was_running {
            let outcome = self.wait_until_finished(deadline).await;
            if matches!(outcome, BuildWait::Building { .. }) {
                return outcome;
            }
        }
        self.spawn_if_idle();
        self.wait_until_finished(deadline).await
    }

    fn spawn_if_idle(&self) {
        let id = {
            let mut guard = lock_recover(&self.state);
            if matches!(guard.phase, BuildPhase::Running { .. }) {
                return;
            }
            let id = guard.next_id;
            guard.next_id += 1;
            guard.phase = BuildPhase::Running {
                started: TokioInstant::now(),
            };
            id
        };
        self.updates.send_replace(id);

        let builder = Arc::clone(&self.builder);
        let state = Arc::clone(&self.state);
        let updates = Arc::clone(&self.updates);
        let spawned = std::thread::Builder::new()
            .name("oxysol-mcp-build".to_owned())
            .spawn(move || {
                let result = match catch_unwind(AssertUnwindSafe(|| builder.build())) {
                    Ok(Ok(built)) => Ok(built),
                    Ok(Err(err)) => Err(crate::error::describe_error(&err)),
                    Err(_) => Err("game build thread panicked".to_owned()),
                };
                {
                    let mut guard = lock_recover(&state);
                    guard.phase = BuildPhase::Finished { id, result };
                }
                updates.send_replace(id);
            });
        if let Err(err) = spawned {
            let mut guard = lock_recover(&self.state);
            guard.phase = BuildPhase::Finished {
                id,
                result: Err(format!("cannot spawn build thread: {err}")),
            };
            drop(guard);
            self.updates.send_replace(id);
        }
    }

    async fn wait_until_finished(&self, deadline: TokioInstant) -> BuildWait {
        let mut rx = self.updates.subscribe();
        loop {
            let remaining = match self.snapshot_phase(deadline) {
                PhaseCheck::Done(wait) => return wait,
                PhaseCheck::Wait(left) => left,
            };
            match tokio::time::timeout(remaining, rx.changed()).await {
                Ok(Ok(())) => {}
                Ok(Err(_)) => return BuildWait::Failed("build coordinator closed".to_owned()),
                Err(_) => return self.finish_after_timeout(),
            }
        }
    }

    fn snapshot_phase(&self, deadline: TokioInstant) -> PhaseCheck {
        let guard = lock_recover(&self.state);
        match &guard.phase {
            BuildPhase::Idle => PhaseCheck::Done(BuildWait::Failed("no build has started".into())),
            BuildPhase::Finished {
                id,
                result: Ok(built),
            } => PhaseCheck::Done(BuildWait::Ready {
                id: *id,
                built: built.clone(),
            }),
            BuildPhase::Finished {
                result: Err(message),
                ..
            } => PhaseCheck::Done(BuildWait::Failed(message.clone())),
            BuildPhase::Running { started, .. } => {
                let left = deadline.saturating_duration_since(TokioInstant::now());
                if left.is_zero() {
                    PhaseCheck::Done(BuildWait::Building {
                        elapsed: started.elapsed(),
                    })
                } else {
                    PhaseCheck::Wait(left)
                }
            }
        }
    }

    fn finish_after_timeout(&self) -> BuildWait {
        let guard = lock_recover(&self.state);
        match &guard.phase {
            BuildPhase::Running { started, .. } => BuildWait::Building {
                elapsed: started.elapsed(),
            },
            BuildPhase::Finished {
                id,
                result: Ok(built),
            } => BuildWait::Ready {
                id: *id,
                built: built.clone(),
            },
            BuildPhase::Finished {
                result: Err(message),
                ..
            } => BuildWait::Failed(message.clone()),
            BuildPhase::Idle => BuildWait::Failed("no build has started".to_owned()),
        }
    }
}

enum PhaseCheck {
    Done(BuildWait),
    Wait(Duration),
}

fn lock_recover<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
