//! Runs `cargo run -q -p xtask -- mst timeline <id> --json` without blocking the MCP event loop.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::sync::oneshot;

const BUILD_TARGET_VARIABLE: &str = "CARGO_BUILD_TARGET";
const TIMELINE_TIMEOUT: Duration = Duration::from_secs(120);
const POLL_INTERVAL: Duration = Duration::from_millis(25);
const MAX_ERROR_CHARS: usize = 800;

/// Spawns `xtask mst timeline <id> --json` on a worker thread and waits asynchronously.
pub(crate) async fn run_xtask_timeline(repo_root: &Path, id: &str) -> Result<Value, String> {
    let root = repo_root.to_path_buf();
    let piece_id = id.to_owned();
    let cancelled = Arc::new(AtomicBool::new(false));
    let cancel_flag = Arc::clone(&cancelled);
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        if tx
            .send(run_xtask_blocking(&root, &piece_id, &cancel_flag))
            .is_err()
        {
            eprintln!("oxysol-mcp: timeline receiver dropped for `{piece_id}`");
        }
    });
    match tokio::time::timeout(TIMELINE_TIMEOUT, rx).await {
        Ok(Ok(result)) => result,
        Ok(Err(_)) => Err(format!(
            "`cargo xtask mst timeline {id} --json` worker ended unexpectedly"
        )),
        Err(_) => {
            cancelled.store(true, Ordering::Relaxed);
            Err(timeout_error(id))
        }
    }
}

fn run_xtask_blocking(repo_root: &Path, id: &str, cancelled: &AtomicBool) -> Result<Value, String> {
    let mut child = Command::new("cargo")
        .current_dir(repo_root)
        .env_remove(BUILD_TARGET_VARIABLE)
        .args([
            "run", "-q", "-p", "xtask", "--", "mst", "timeline", id, "--json",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("cannot start `cargo xtask mst timeline {id} --json`: {err}"))?;

    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    let out_reader = std::thread::spawn(move || read_pipe(&mut stdout));
    let err_reader = std::thread::spawn(move || read_pipe(&mut stderr));

    let status = wait_child(&mut child, id, cancelled)?;
    let stdout_bytes = out_reader
        .join()
        .unwrap_or_else(|_| Err(io::Error::other("stdout reader panicked")))
        .map_err(|err| format!("cannot read stdout of `cargo xtask mst timeline {id}`: {err}"))?;
    let stderr_bytes = err_reader
        .join()
        .unwrap_or_else(|_| Err(io::Error::other("stderr reader panicked")))
        .map_err(|err| format!("cannot read stderr of `cargo xtask mst timeline {id}`: {err}"))?;
    parse_timeline_output(id, status, &stdout_bytes, &stderr_bytes)
}

fn wait_child(child: &mut Child, id: &str, cancelled: &AtomicBool) -> Result<ExitStatus, String> {
    let deadline = Instant::now() + TIMELINE_TIMEOUT;
    loop {
        if cancelled.load(Ordering::Relaxed) || Instant::now() >= deadline {
            stop_child(child, id);
            return Err(timeout_error(id));
        }
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => std::thread::sleep(POLL_INTERVAL),
            Err(err) => {
                stop_child(child, id);
                return Err(format!(
                    "cannot wait for `cargo xtask mst timeline {id} --json`: {err}"
                ));
            }
        }
    }
}

fn stop_child(child: &mut Child, id: &str) {
    if let Err(err) = child.kill()
        && err.kind() != io::ErrorKind::InvalidInput
    {
        eprintln!("oxysol-mcp: cannot stop timeline child for `{id}`: {err}");
    }
    if let Err(err) = child.wait() {
        eprintln!("oxysol-mcp: cannot reap timeline child for `{id}`: {err}");
    }
}

fn parse_timeline_output(
    id: &str,
    status: ExitStatus,
    stdout_bytes: &[u8],
    stderr_bytes: &[u8],
) -> Result<Value, String> {
    if !status.success() {
        let stderr_text = trim_excerpt(&String::from_utf8_lossy(stderr_bytes));
        let detail = if stderr_text.is_empty() {
            format!("exited with {status}")
        } else {
            stderr_text
        };
        return Err(format!(
            "`cargo xtask mst timeline {id} --json` failed: {detail}"
        ));
    }
    serde_json::from_slice(stdout_bytes).map_err(|err| {
        let preview = trim_excerpt(&String::from_utf8_lossy(stdout_bytes));
        format!(
            "invalid JSON from `cargo xtask mst timeline {id} --json`: {err} (output: {preview})"
        )
    })
}

fn timeout_error(id: &str) -> String {
    format!(
        "timed out after {} s running `cargo xtask mst timeline {id} --json`",
        TIMELINE_TIMEOUT.as_secs()
    )
}

fn read_pipe(pipe: &mut Option<impl Read>) -> io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    if let Some(reader) = pipe.as_mut() {
        reader.read_to_end(&mut buf)?;
    }
    Ok(buf)
}

fn trim_excerpt(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= MAX_ERROR_CHARS {
        return trimmed.to_owned();
    }
    trimmed.chars().take(MAX_ERROR_CHARS).collect()
}
