//! Real OS child process for `--dev-bridge`: copied binary, background pipe I/O and reaping.

use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use serde_json::Value;
use tempfile::TempDir;
use tokio::sync::oneshot;

use super::spawn::spawn_when_not_busy;
use super::{BoxLocalFuture, GAME_QUIT_TIMEOUT, GameLauncher, ProcessError, RunningGame};

/// Prefix of the private temp folder holding a copied game executable so builds are never locked.
const GAME_COPY_FOLDER_PREFIX: &str = "oxysol-mcp-bin-";

/// Poll step while waiting for a game child to exit cleanly after `quit`.
const QUIT_POLL_INTERVAL: Duration = Duration::from_millis(20);

/// Tries to remove the private copy folder after its game exited. Windows can keep the program
/// file of a process that has just ended open for a moment, so one try is not enough.
const COPY_REMOVE_ATTEMPTS: u32 = 50;

/// Pause between two tries to remove the copy folder; with the attempts about one second in all.
const COPY_REMOVE_INTERVAL: Duration = Duration::from_millis(20);

enum IoMessage {
    Request {
        command: Value,
        reply: oneshot::Sender<Result<Value, ProcessError>>,
    },
    Quit,
}

struct ChildGuard {
    child: Child,
    copy_dir: TempDir,
}

/// Live `--dev-bridge` child process running from a private copy of the built binary.
struct GameProcess {
    io_tx: Option<mpsc::Sender<IoMessage>>,
    guard: Arc<Mutex<Option<ChildGuard>>>,
    alive: bool,
    quit_sent: bool,
}

impl GameProcess {
    fn spawn_blocking(binary: &Path, copies_in: Option<&Path>) -> Result<Self, ProcessError> {
        let mut folder = tempfile::Builder::new();
        folder.prefix(GAME_COPY_FOLDER_PREFIX);
        let copy_dir = match copies_in {
            Some(parent) => folder.tempdir_in(parent),
            None => folder.tempdir(),
        }
        .map_err(ProcessError::TempDir)?;
        let file_name = binary
            .file_name()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(format!("oxysol{}", std::env::consts::EXE_SUFFIX)));
        let copy_path = copy_dir.path().join(file_name);
        std::fs::copy(binary, &copy_path).map_err(|source| ProcessError::CopyBinary {
            from: binary.to_path_buf(),
            to: copy_path.clone(),
            source,
        })?;

        let mut command = Command::new(&copy_path);
        command
            .arg("--dev-bridge")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        let mut child =
            spawn_when_not_busy(|| command.spawn()).map_err(|source| ProcessError::Spawn {
                path: copy_path,
                source,
            })?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            kill_and_reap_child(&mut child);
            return Err(ProcessError::MissingPipes);
        };

        let (io_tx, io_rx) = mpsc::channel();
        if let Err(source) = std::thread::Builder::new()
            .name("oxysol-mcp-game-io".to_owned())
            .spawn(move || run_pipe_loop(io_rx, stdin, stdout))
        {
            kill_and_reap_child(&mut child);
            return Err(ProcessError::IoThread(source));
        }

        Ok(Self {
            io_tx: Some(io_tx),
            guard: Arc::new(Mutex::new(Some(ChildGuard { child, copy_dir }))),
            alive: true,
            quit_sent: false,
        })
    }

    async fn kill_now(&mut self) {
        self.alive = false;
        self.io_tx = None;
        reap_off_thread(&self.guard, Duration::ZERO).await;
    }
}

impl RunningGame for GameProcess {
    fn is_alive(&self) -> bool {
        self.alive && is_running(&self.guard)
    }

    fn request(
        &mut self,
        command: Value,
        timeout: Duration,
    ) -> BoxLocalFuture<'_, Result<Value, ProcessError>> {
        Box::pin(async move {
            let Some(tx) = self.io_tx.as_ref() else {
                self.alive = false;
                return Err(ProcessError::Exited {
                    detail: "game process is no longer running".to_owned(),
                });
            };
            if command.get("cmd").and_then(Value::as_str) == Some("quit") {
                self.quit_sent = true;
            }
            let (reply_tx, reply_rx) = oneshot::channel();
            if tx
                .send(IoMessage::Request {
                    command,
                    reply: reply_tx,
                })
                .is_err()
            {
                self.kill_now().await;
                return Err(ProcessError::Exited {
                    detail: "game I/O pipe closed".to_owned(),
                });
            }
            match tokio::time::timeout(timeout, reply_rx).await {
                Ok(Ok(Ok(response))) => Ok(response),
                Ok(Ok(Err(err))) => {
                    self.kill_now().await;
                    Err(err)
                }
                Ok(Err(_)) => {
                    self.kill_now().await;
                    Err(ProcessError::Exited {
                        detail: "game I/O thread exited".to_owned(),
                    })
                }
                Err(_) => {
                    self.kill_now().await;
                    Err(ProcessError::TimedOut { limit: timeout })
                }
            }
        })
    }

    fn shutdown(&mut self) -> BoxLocalFuture<'_, ()> {
        Box::pin(async move {
            self.alive = false;
            let grace = match self.io_tx.take() {
                Some(tx) if self.quit_sent => {
                    drop(tx);
                    GAME_QUIT_TIMEOUT
                }
                Some(tx) if tx.send(IoMessage::Quit).is_ok() => GAME_QUIT_TIMEOUT,
                Some(_) | None => Duration::ZERO,
            };
            reap_off_thread(&self.guard, grace).await;
        })
    }
}

impl Drop for GameProcess {
    fn drop(&mut self) {
        self.alive = false;
        if let Some(tx) = self.io_tx.take()
            && !self.quit_sent
            && tx.send(IoMessage::Quit).is_ok()
        {
            reap_child(&self.guard, GAME_QUIT_TIMEOUT);
            return;
        }
        reap_child(&self.guard, Duration::ZERO);
    }
}

/// Real launcher that copies and starts [`GameProcess`] off the async thread.
#[derive(Debug, Default)]
pub(crate) struct ChildGameLauncher {
    /// Where the private copies go; the system's temp folder when `None`.
    copies_in: Option<PathBuf>,
}

impl ChildGameLauncher {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    #[cfg(test)]
    pub(crate) fn with_copies_in(parent: PathBuf) -> Self {
        Self {
            copies_in: Some(parent),
        }
    }
}

impl GameLauncher for ChildGameLauncher {
    fn launch(
        &self,
        binary: PathBuf,
    ) -> BoxLocalFuture<'_, Result<Box<dyn RunningGame>, ProcessError>> {
        let copies_in = self.copies_in.clone();
        Box::pin(async move {
            let (tx, rx) = oneshot::channel();
            std::thread::Builder::new()
                .name("oxysol-mcp-launch".to_owned())
                .spawn(move || {
                    let outcome = GameProcess::spawn_blocking(&binary, copies_in.as_deref());
                    if tx.send(outcome).is_err() {
                        eprintln!("oxysol-mcp: launch caller dropped before spawn finished");
                    }
                })
                .map_err(ProcessError::IoThread)?;
            let process = match rx.await {
                Ok(inner) => inner?,
                Err(_) => {
                    return Err(ProcessError::Exited {
                        detail: "game launch worker exited".to_owned(),
                    });
                }
            };
            Ok(Box::new(process) as Box<dyn RunningGame>)
        })
    }
}

fn run_pipe_loop(rx: mpsc::Receiver<IoMessage>, mut stdin: ChildStdin, stdout: ChildStdout) {
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    while let Ok(message) = rx.recv() {
        match message {
            IoMessage::Quit => {
                if let Err(err) = write_line(&mut stdin, "{\"cmd\":\"quit\"}")
                    && err.kind() != io::ErrorKind::BrokenPipe
                {
                    eprintln!("oxysol-mcp: cannot send quit to game: {err}");
                }
                break;
            }
            IoMessage::Request { command, reply } => {
                let outcome = exchange_one(&mut stdin, &mut reader, &mut line, &command);
                let fatal = outcome.is_err();
                if reply.send(outcome).is_err() || fatal {
                    break;
                }
            }
        }
    }
}

fn write_line(stdin: &mut ChildStdin, payload: &str) -> io::Result<()> {
    stdin.write_all(payload.as_bytes())?;
    stdin.write_all(b"\n")?;
    stdin.flush()
}

fn exchange_one(
    stdin: &mut ChildStdin,
    reader: &mut BufReader<ChildStdout>,
    line: &mut String,
    command: &Value,
) -> Result<Value, ProcessError> {
    let encoded = serde_json::to_string(command)?;
    write_line(stdin, &encoded).map_err(ProcessError::Write)?;
    line.clear();
    let bytes = reader.read_line(line).map_err(ProcessError::Read)?;
    if bytes == 0 {
        return Err(ProcessError::Exited {
            detail: "game process closed stdout".to_owned(),
        });
    }
    serde_json::from_str(line).map_err(ProcessError::Json)
}

fn is_running(slot: &Mutex<Option<ChildGuard>>) -> bool {
    let mut locked = slot.lock().unwrap_or_else(PoisonError::into_inner);
    locked
        .as_mut()
        .is_some_and(|guard| matches!(guard.child.try_wait(), Ok(None)))
}

fn reap_child(slot: &Mutex<Option<ChildGuard>>, grace: Duration) {
    let mut locked = slot.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(mut guard) = locked.take() else {
        return;
    };
    drop(locked);
    let deadline = Instant::now() + grace;
    loop {
        match guard.child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(QUIT_POLL_INTERVAL),
            Ok(None) | Err(_) => {
                kill_and_reap_child(&mut guard.child);
                break;
            }
        }
    }
    remove_copy_folder(guard.copy_dir);
}

fn remove_copy_folder(dir: TempDir) {
    let path = dir.keep();
    let mut last_error = None;
    for _ in 0..COPY_REMOVE_ATTEMPTS {
        match std::fs::remove_dir_all(&path) {
            Ok(()) => return,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return,
            Err(err) => {
                last_error = Some(err);
                std::thread::sleep(COPY_REMOVE_INTERVAL);
            }
        }
    }
    if let Some(err) = last_error {
        eprintln!(
            "oxysol-mcp: cannot remove the game copy folder {}: {err}",
            path.display()
        );
    }
}

fn kill_and_reap_child(child: &mut Child) {
    if let Err(err) = child.kill()
        && err.kind() != io::ErrorKind::InvalidInput
    {
        eprintln!("oxysol-mcp: cannot kill game process: {err}");
    }
    if let Err(err) = child.wait() {
        eprintln!("oxysol-mcp: cannot wait on game process: {err}");
    }
}

async fn reap_off_thread(slot: &Arc<Mutex<Option<ChildGuard>>>, grace: Duration) {
    let (tx, rx) = oneshot::channel();
    let cloned = Arc::clone(slot);
    let spawned = std::thread::Builder::new()
        .name("oxysol-mcp-reap".to_owned())
        .spawn(move || {
            reap_child(&cloned, grace);
            if tx.send(()).is_err() {
                eprintln!("oxysol-mcp: reap caller dropped before child exited");
            }
        });
    if spawned.is_err() {
        reap_child(slot, grace);
        return;
    }
    if rx.await.is_err() {
        reap_child(slot, Duration::ZERO);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_the_copy_folder_deletes_it_with_its_program_file() {
        let parent = tempfile::tempdir().unwrap();
        let copy = tempfile::Builder::new()
            .prefix(GAME_COPY_FOLDER_PREFIX)
            .tempdir_in(parent.path())
            .unwrap();
        let folder = copy.path().to_path_buf();
        std::fs::write(folder.join("oxysol.exe"), b"program").unwrap();

        remove_copy_folder(copy);

        assert!(!folder.exists());
    }

    #[test]
    fn a_copy_folder_that_is_already_gone_is_no_error() {
        let copy = tempfile::tempdir().unwrap();
        std::fs::remove_dir_all(copy.path()).unwrap();

        remove_copy_folder(copy);
    }
}
