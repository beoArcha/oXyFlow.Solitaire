//! Test-only helpers: temporary directories and git fixtures.

mod git;

pub(crate) use git::{BARE_QUIET_CONFIG, REPO_QUIET_CONFIG, TempRepo, append_config, run_git};

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};

const ATTEMPTS: u32 = 16;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A uniquely named temporary directory that removes itself and its contents when dropped.
///
/// The name combines the process ID with an atomic counter, so concurrent tests in one process
/// never share a directory. `create_dir` fails on an existing name instead of reusing it, and a
/// name taken by a stale or foreign directory is retried with the next counter value.
pub(crate) struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// Creates the directory `oxysol-xtask-<label>-<pid>-<counter>` in the system temporary root.
    pub(crate) fn new(label: &str) -> Self {
        let root = std::env::temp_dir();
        for _ in 0..ATTEMPTS {
            let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = root.join(format!("oxysol-xtask-{label}-{}-{counter}", process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self { path },
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create `{}`: {error}", path.display()),
            }
        }
        panic!("cannot create a unique temporary directory for `{label}` in {ATTEMPTS} attempts");
    }

    /// The path of the created directory.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.path)
            && error.kind() != ErrorKind::NotFound
        {
            eprintln!("warning: cannot remove `{}`: {error}", self.path.display());
        }
    }
}
