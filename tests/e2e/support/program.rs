//! Running the built program as a child process: a temporary home, a fixed language, none of the
//! variables of the host that the game reads, and the exit code with both outputs as text.

use std::path::Path;
use std::process::{Command, ExitStatus};
use std::sync::OnceLock;

use oxysol::logging::LEVEL_VARIABLE;
use oxysol::panic_hook::TEST_PANIC_VARIABLE;
use oxysol::paths::HOME_VARIABLE;
use tempfile::TempDir;

/// The language every child process is given; the tests read the English source text.
const LANGUAGE: &str = "en_US.UTF-8";

/// Variables the host may set and the game reads: the language, the terminal, and the application's
/// own. A child gets none of them, whatever the machine running the tests has.
const HOST_VARIABLES: [&str; 11] = [
    "LC_ALL",
    "LC_MESSAGES",
    "LANG",
    "TERMINAL",
    "COLORTERM",
    "TERM",
    "SSH_CONNECTION",
    "SSH_TTY",
    "WT_SESSION",
    LEVEL_VARIABLE,
    TEST_PANIC_VARIABLE,
];

/// A temporary application home, removed when the test that made it ends. Nothing here returns
/// early: a home that cannot be made, or a program that cannot be started, fails the calling test.
pub(crate) struct Home {
    dir: TempDir,
}

impl Home {
    pub(crate) fn new() -> Self {
        Self {
            dir: tempfile::tempdir().expect("a temporary home for the program"),
        }
    }

    pub(crate) fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Runs the program with this home as `OXYSOL_HOME`.
    pub(crate) fn run(&self, args: &[&str]) -> Run {
        self.run_with(args, &[])
    }

    /// The same, with `env` set after the variables of the host are removed.
    pub(crate) fn run_with(&self, args: &[&str], env: &[(&str, &str)]) -> Run {
        run_with_home(self.path(), args, env)
    }
}

/// What a finished child process left behind: its exit status and both outputs as text.
pub(crate) struct Run {
    status: ExitStatus,
    stdout: String,
    stderr: String,
}

impl Run {
    pub(crate) fn succeeded(&self) -> bool {
        self.status.success()
    }

    /// The exit code, or `None` when the operating system ended the process with a signal.
    pub(crate) fn code(&self) -> Option<i32> {
        self.status.code()
    }

    pub(crate) fn stdout(&self) -> &str {
        &self.stdout
    }

    pub(crate) fn stderr(&self) -> &str {
        &self.stderr
    }
}

/// The output of `--version`, from one process for the tests that read it.
pub(crate) fn version() -> &'static Run {
    static VERSION: OnceLock<Run> = OnceLock::new();
    VERSION.get_or_init(|| Home::new().run(&["--version"]))
}

/// The output of `--help`, from one process for the tests that read its text.
pub(crate) fn help() -> &'static Run {
    static HELP: OnceLock<Run> = OnceLock::new();
    HELP.get_or_init(|| Home::new().run(&["--help"]))
}

fn run_with_home(home: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxysol"));
    command.args(args).env(HOME_VARIABLE, home);
    for name in HOST_VARIABLES {
        command.env_remove(name);
    }
    command.env("LC_ALL", LANGUAGE);
    for (name, value) in env {
        command.env(name, value);
    }
    let output = command
        .output()
        .expect("the built program starts and finishes");
    Run {
        status: output.status,
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}
