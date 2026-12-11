//! Test git fixtures: a temporary repository and the `git` runner that ignores the host's
//! configuration.
//!
//! Every fixture command reads no system or global config and carries a test identity and quiet
//! settings, so a developer's signing, hooks or maintenance cannot change a fixture. The same
//! identity and signing settings are written into a repository's config for the commands under
//! test, which run `git` without the fixture environment.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::process::Command;

use super::TempDir;

/// A path that `git` reads as an empty config file, so no global config is loaded.
const NULL_CONFIG: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };

/// The identity and quiet settings of every fixture command: no signing, automatic `gc`, detached
/// maintenance or `fsmonitor`, which would start a daemon that outlives the test.
const FIXTURE_GIT: [&str; 18] = [
    "-c",
    "user.name=Test",
    "-c",
    "user.email=test@example.invalid",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "tag.gpgsign=false",
    "-c",
    "core.fsmonitor=false",
    "-c",
    "gc.auto=0",
    "-c",
    "gc.autoDetach=false",
    "-c",
    "maintenance.auto=false",
    "-c",
    "maintenance.autoDetach=false",
];

/// Written into `repo/.git/config`: the commands under test run `git` without the fixture
/// environment and must still use the test identity and never sign or start background work.
pub(crate) const REPO_QUIET_CONFIG: &str = "\
[user]\n\
\tname = Test\n\
\temail = test@example.invalid\n\
[commit]\n\
\tgpgsign = false\n\
[tag]\n\
\tgpgsign = false\n\
[core]\n\
\tfsmonitor = false\n\
[gc]\n\
\tauto = 0\n\
\tautoDetach = false\n\
[maintenance]\n\
\tauto = false\n\
\tautoDetach = false\n";

/// Written into a bare remote's `config`: `git push` unsets `GIT_CONFIG_PARAMETERS` before it
/// starts `git-receive-pack`, so the remote process needs the quiet settings from the file rather
/// than from command-line `-c` flags.
pub(crate) const BARE_QUIET_CONFIG: &str = "\
[gc]\n\
\tauto = 0\n\
\tautoDetach = false\n\
[maintenance]\n\
\tauto = false\n\
\tautoDetach = false\n\
[receive]\n\
\tautogc = false\n";

/// Appends a config section to a git config file that `git init` has already created.
pub(crate) fn append_config(config: &Path, section: &str) {
    let mut file = OpenOptions::new()
        .append(true)
        .open(config)
        .expect("open git config");
    file.write_all(section.as_bytes())
        .expect("append git config");
}

/// A temporary folder with an empty repository on `main` whose config carries the quiet settings.
pub(crate) struct TempRepo {
    dir: TempDir,
}

impl TempRepo {
    /// Creates the folder and initializes the repository in it.
    pub(crate) fn new(label: &str) -> Self {
        let dir = TempDir::new(label);
        run_git(dir.path(), &["init", "-q", "-b", "main"]);
        append_config(&dir.path().join(".git/config"), REPO_QUIET_CONFIG);
        Self { dir }
    }

    /// The root of the repository, which is the root of the temporary folder.
    pub(crate) fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Runs `git` in the repository.
    pub(crate) fn git(&self, args: &[&str]) -> String {
        run_git(self.path(), args)
    }
}

/// Runs `git` in `dir` and returns its standard output, with the host's system and global config
/// ignored. Panics with the command and git's stderr when git cannot start or exits non-zero.
pub(crate) fn run_git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", NULL_CONFIG)
        .args(FIXTURE_GIT)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|error| panic!("cannot start `git {}`: {error}", args.join(" ")));
    assert!(
        output.status.success(),
        "`git {}` failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}
