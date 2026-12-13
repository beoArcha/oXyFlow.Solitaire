//! Real `cargo build` invocation for the game binary, detached so it survives server exit.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

use super::{
    BUILD_STDERR_TAIL_LINES, BinaryStamp, BuildError, BuildRevision, BuiltGame, GameBuilder,
};

/// Binary stem built by `cargo build --no-default-features --features dev-bridge`.
const GAME_BINARY_STEM: &str = "oxysol";

/// Cargo puts the program in another folder when this variable names a target, even the machine's own.
const BUILD_TARGET_VARIABLE: &str = "CARGO_BUILD_TARGET";

#[cfg(windows)]
/// Windows creation flag placing `cargo` in its own process group so console signals skip it.
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

static STDERR_LOG_SEQ: AtomicU64 = AtomicU64::new(1);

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
        fs::create_dir_all(&self.target_dir).map_err(|source| BuildError::PrepareDir {
            path: self.target_dir.clone(),
            source,
        })?;
        let revision = read_git_revision(&self.repo_root);
        let seq = STDERR_LOG_SEQ.fetch_add(1, Ordering::Relaxed);
        let stderr_path = self
            .target_dir
            .join(format!("build-{}-{seq}.stderr.log", std::process::id()));
        let stderr_file = File::create(&stderr_path).map_err(|source| BuildError::LogFile {
            path: stderr_path.clone(),
            source,
        })?;

        let mut command = Command::new("cargo");
        command
            .current_dir(&self.repo_root)
            .env_remove(BUILD_TARGET_VARIABLE)
            .args([
                "build",
                "-q",
                "--no-default-features",
                "--features",
                "dev-bridge",
                "--target-dir",
            ])
            .arg(&self.target_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(stderr_file));
        detach_process_group(&mut command);

        let mut child = command.spawn().map_err(BuildError::Spawn)?;
        let status = child.wait().map_err(BuildError::Wait)?;
        let stderr_tail = read_stderr_tail(&stderr_path, BUILD_STDERR_TAIL_LINES);
        remove_temp_log(&stderr_path);

        if !status.success() {
            let detail = if stderr_tail.is_empty() {
                format!("cargo build exited with {status}")
            } else {
                stderr_tail
            };
            return Err(BuildError::Failed {
                stderr_tail: detail,
            });
        }

        let binary = self.target_dir.join("debug").join(format!(
            "{GAME_BINARY_STEM}{}",
            std::env::consts::EXE_SUFFIX
        ));
        let meta = fs::metadata(&binary).map_err(|source| BuildError::MissingBinary {
            path: binary.clone(),
            source,
        })?;
        Ok(BuiltGame {
            binary,
            stamp: stamp_from_metadata(&meta),
            revision,
        })
    }
}

#[cfg(windows)]
fn detach_process_group(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(CREATE_NEW_PROCESS_GROUP);
}

#[cfg(unix)]
fn detach_process_group(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

#[cfg(not(any(windows, unix)))]
fn detach_process_group(_command: &mut Command) {}

fn stamp_from_metadata(meta: &fs::Metadata) -> BinaryStamp {
    let modified_nanos = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos());
    BinaryStamp {
        len: meta.len(),
        modified_nanos,
    }
}

fn read_git_revision(repo_root: &Path) -> Option<BuildRevision> {
    let commit_out = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["rev-parse", "--short", "HEAD"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !commit_out.status.success() {
        return None;
    }
    let commit = String::from_utf8_lossy(&commit_out.stdout)
        .trim()
        .to_owned();
    if commit.is_empty() {
        return None;
    }
    let status_out = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["status", "--porcelain"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !status_out.status.success() {
        return None;
    }
    let has_changes = !String::from_utf8_lossy(&status_out.stdout)
        .trim()
        .is_empty();
    Some(BuildRevision {
        commit,
        has_changes,
    })
}

fn read_stderr_tail(path: &Path, max_lines: usize) -> String {
    let Ok(bytes) = fs::read(path) else {
        return String::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n").trim().to_owned()
}

fn remove_temp_log(path: &Path) {
    if let Err(err) = fs::remove_file(path)
        && err.kind() != io::ErrorKind::NotFound
    {
        eprintln!("oxysol-mcp: cannot remove {}: {err}", path.display());
    }
}
