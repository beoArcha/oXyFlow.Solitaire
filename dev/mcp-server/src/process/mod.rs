//! Child game process driving `oxysol --dev-bridge` over line-delimited JSON on its own thread.

mod child;
mod spawn;

use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::time::Duration;

use serde_json::Value;
use thiserror::Error;

pub(crate) use child::ChildGameLauncher;

/// Grace period after sending `quit` and closing child `stdin` before killing the game process.
pub(crate) const GAME_QUIT_TIMEOUT: Duration = Duration::from_secs(2);

/// Maximum time the server waits for one bridge JSON line from a running game before declaring it
/// dead and killing it: long enough for a screenshot of a debug build while another build runs.
pub(crate) const GAME_RESPONSE_TIMEOUT: Duration = Duration::from_secs(30);

/// Local (non-`Send`) boxed future returned by async traits on the server's `LocalSet`.
pub(crate) type BoxLocalFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// Errors returned when copying, starting, or talking to the game process.
#[derive(Debug, Error)]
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
    #[error("cannot start game I/O thread")]
    IoThread(#[source] io::Error),
    #[error("cannot write bridge command to game process")]
    Write(#[source] io::Error),
    #[error("cannot read bridge response from game process")]
    Read(#[source] io::Error),
    #[error("game process returned invalid JSON")]
    Json(#[from] serde_json::Error),
    #[error("game process exited unexpectedly: {detail}")]
    Exited { detail: String },
    #[error("game process did not answer within {} s and was stopped", limit.as_secs())]
    TimedOut { limit: Duration },
}

/// One running game instance driven asynchronously so pipe I/O never blocks MCP `ping`/`tools/list`.
pub(crate) trait RunningGame {
    /// Returns `false` once the game process has exited, timed out, or closed its pipe.
    fn is_alive(&self) -> bool;

    /// Sends one bridge command and awaits its JSON response up to `timeout`.
    fn request(
        &mut self,
        command: Value,
        timeout: Duration,
    ) -> BoxLocalFuture<'_, Result<Value, ProcessError>>;

    /// Ends the game cleanly (`quit`, close input, brief wait, then kill if still running).
    fn shutdown(&mut self) -> BoxLocalFuture<'_, ()>;
}

/// Starts a game instance off the async thread; tests inject a fake launcher.
pub(crate) trait GameLauncher: 'static {
    fn launch(
        &self,
        binary: PathBuf,
    ) -> BoxLocalFuture<'_, Result<Box<dyn RunningGame>, ProcessError>>;
}
