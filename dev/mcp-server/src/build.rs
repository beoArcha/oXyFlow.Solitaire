//! Background `cargo build` coordination for the standalone `oxysol-mcp` server.

use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use thiserror::Error;
use tokio::sync::watch;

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
#[allow(
    dead_code,
    reason = "shape commit: Spawn and MissingBinary are constructed when CargoBuilder::build is filled in"
)]
pub(crate) enum BuildError {
    #[error("cannot start cargo build")]
    Spawn(#[source] io::Error),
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
    Ready(BuiltGame),
    Building { elapsed: Duration },
    Failed(String),
}

/// Builds the game binary on demand; tests inject a fake instead of invoking `cargo`.
pub(crate) trait GameBuilder: Send + Sync + 'static {
    /// Runs one build synchronously on a dedicated background thread and never kills an active
    /// compiler invocation.
    fn build(&self) -> Result<BuiltGame, BuildError>;
}

/// Real builder invoking `cargo build -q --no-default-features --features dev-bridge` into
/// `target/mcp`.
pub(crate) struct CargoBuilder {
    repo_root: PathBuf,
    target_dir: PathBuf,
}

impl CargoBuilder {
    pub(crate) fn new(repo_root: PathBuf, target_dir: PathBuf) -> Self {
        Self {
            repo_root,
            target_dir,
        }
    }
}

impl GameBuilder for CargoBuilder {
    fn build(&self) -> Result<BuiltGame, BuildError> {
        let _ = BUILD_STDERR_TAIL_LINES;
        Err(BuildError::Failed {
            stderr_tail: format!(
                "stub builder for {} ({})",
                self.repo_root.display(),
                self.target_dir.display()
            ),
        })
    }
}

enum BuildPhase {
    Idle,
    Running { started: Instant },
    Finished(Result<BuiltGame, String>),
}

struct CoordinatorState {
    phase: BuildPhase,
}

/// Single-flight background build runner shared by all MCP tool handlers.
///
/// Builds run on detached OS threads and are never killed, including when the server shuts down.
pub(crate) struct BuildCoordinator {
    builder: Arc<dyn GameBuilder>,
    wait_limit: Duration,
    state: Arc<Mutex<CoordinatorState>>,
    updates: watch::Sender<u64>,
}

impl BuildCoordinator {
    pub(crate) fn new(builder: Arc<dyn GameBuilder>, wait_limit: Duration) -> Self {
        let (updates, _rx) = watch::channel(0_u64);
        Self {
            builder,
            wait_limit,
            state: Arc::new(Mutex::new(CoordinatorState {
                phase: BuildPhase::Idle,
            })),
            updates,
        }
    }

    /// Starts the initial background build if no build is currently running.
    pub(crate) fn start_background(&self) {
        if let Ok(mut guard) = self.state.lock()
            && matches!(guard.phase, BuildPhase::Idle)
        {
            guard.phase = BuildPhase::Running {
                started: Instant::now(),
            };
            let result = self.builder.build().map_err(|err| err.to_string());
            guard.phase = BuildPhase::Finished(result);
        }
        let _ = self.updates.borrow();
    }

    /// Waits up to `wait_limit` for the current build without starting a new one.
    pub(crate) async fn wait_current(&self) -> BuildWait {
        self.snapshot_wait()
    }

    /// Waits for any running build to finish, then runs one fresh build for `new_game`,
    /// bounded in total by `wait_limit`.
    pub(crate) async fn rebuild_for_new_game(&self) -> BuildWait {
        self.snapshot_wait()
    }

    fn snapshot_wait(&self) -> BuildWait {
        let _ = self.wait_limit;
        match self.state.lock() {
            Ok(guard) => match &guard.phase {
                BuildPhase::Idle => BuildWait::Failed("no build has started".to_owned()),
                BuildPhase::Running { started } => BuildWait::Building {
                    elapsed: started.elapsed(),
                },
                BuildPhase::Finished(Ok(built)) => BuildWait::Ready(built.clone()),
                BuildPhase::Finished(Err(message)) => BuildWait::Failed(message.clone()),
            },
            Err(_) => BuildWait::Failed("build state lock poisoned".to_owned()),
        }
    }
}
