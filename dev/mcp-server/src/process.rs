//! Child game process driving `oxysol --dev-bridge` over line-delimited JSON.

use std::io::{self, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout};
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;
use thiserror::Error;

use crate::BridgeHandler;

/// Grace period after sending `quit` and closing child `stdin` before killing the game process.
pub(crate) const GAME_QUIT_TIMEOUT: Duration = Duration::from_secs(2);

/// Errors returned when copying or starting the game process.
#[derive(Debug, Error)]
#[allow(
    dead_code,
    reason = "shape commit: variants are constructed when GameProcess::spawn is filled in"
)]
pub(crate) enum ProcessError {
    #[error("cannot create a private folder for the game binary")]
    TempDir(#[source] io::Error),
    #[error("cannot copy game binary from {} to {}", from.display(), to.display())]
    CopyBinary {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot start game binary {}", path.display())]
    Spawn {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("started game process is missing its piped stdin or stdout")]
    MissingPipes,
}

/// One running game instance spoken to synchronously through [`BridgeHandler`].
pub(crate) trait RunningGame: BridgeHandler {
    /// Returns `false` once the game process has exited or closed its bridge pipe.
    fn is_alive(&self) -> bool;

    /// Ends the game cleanly (`quit`, close input, brief wait, then kill if still running).
    fn shutdown(&mut self);
}

/// Starts a game instance from a built binary path; tests inject a fake launcher.
pub(crate) trait GameLauncher: 'static {
    fn launch(&self, binary: &Path) -> Result<Box<dyn RunningGame>, ProcessError>;
}

/// Live `--dev-bridge` child process running from a private copy of the built binary.
pub(crate) struct GameProcess {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    _copy_dir: TempDir,
    alive: bool,
}

impl GameProcess {
    /// Copies `binary` into a private temp folder and spawns it with `--dev-bridge`.
    pub(crate) fn spawn(binary: &Path) -> Result<Self, ProcessError> {
        Err(ProcessError::Spawn {
            path: binary.to_path_buf(),
            source: io::Error::other("stub"),
        })
    }
}

impl BridgeHandler for GameProcess {
    fn handle(&mut self, command: Value) -> Value {
        let _ = (&command, &self.stdin, self.stdout.buffer());
        self.alive = false;
        json!({
            "frame_id": Value::Null,
            "ok": false,
            "error": "stub game process",
            "events": [],
            "warnings": [],
        })
    }
}

impl RunningGame for GameProcess {
    fn is_alive(&self) -> bool {
        self.alive
    }

    fn shutdown(&mut self) {
        let _ = GAME_QUIT_TIMEOUT;
        self.alive = false;
        self.stdin = None;
        if let Ok(None) = self.child.try_wait() {}
    }
}

impl Drop for GameProcess {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Real launcher that starts [`GameProcess`] from a copied binary.
#[derive(Debug, Default)]
pub(crate) struct ChildGameLauncher;

impl ChildGameLauncher {
    pub(crate) fn new() -> Self {
        Self
    }
}

impl GameLauncher for ChildGameLauncher {
    fn launch(&self, binary: &Path) -> Result<Box<dyn RunningGame>, ProcessError> {
        let process = GameProcess::spawn(binary)?;
        Ok(Box::new(process))
    }
}
