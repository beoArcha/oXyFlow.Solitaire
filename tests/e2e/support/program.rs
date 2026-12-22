//! Running the built program as a child process: a temporary home, a fixed language, none of the
//! variables of the host that the game reads, and the exit code with both outputs as text.

use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use oxysol::logging::{LEVEL_VARIABLE, RELAUNCH_VARIABLE};
use oxysol::panic_hook::TEST_PANIC_VARIABLE;
use oxysol::paths::HOME_VARIABLE;
use tempfile::TempDir;

/// How often a start is tried when the program file is still busy (`ETXTBSY`): a copy made by one
/// test can stay open for writing in a process that another test thread is forking at that moment.
const BUSY_ATTEMPTS: u32 = 20;

/// The pause before the next start of a busy program file.
const BUSY_PAUSE: Duration = Duration::from_millis(25);

/// The language every child process is given; the tests read the English source text.
const LANGUAGE: &str = "en_US.UTF-8";

/// Variables the host may set and the game reads: the language, the terminal, and the application's
/// own. A child gets none of them, whatever the machine running the tests has.
const HOST_VARIABLES: [&str; 12] = [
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
    RELAUNCH_VARIABLE,
];

/// The program built from this crate, which every test runs.
pub(crate) fn built_binary() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_oxysol"))
}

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

    /// The command a run would start, prepared but not started, for a test of the harness itself.
    pub(crate) fn command(&self, args: &[&str], env: &[(&str, &str)]) -> Command {
        prepare(built_binary(), Some(self.path()), args, env)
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

/// The output of `--help`, from one process for every test that reads its text.
pub(crate) fn help() -> &'static Run {
    static HELP: OnceLock<Run> = OnceLock::new();
    HELP.get_or_init(|| Home::new().run(&["--lang", "en-US", "--help"]))
}

/// Runs the built program with `home` as `OXYSOL_HOME`; `args` follow the program name.
pub(crate) fn run_with_home(home: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
    run(built_binary(), Some(home), args, env)
}

/// Runs a copy of the program that finds its data beside itself: `OXYSOL_HOME` is not set.
pub(crate) fn run_beside(program: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
    run(program, None, args, env)
}

fn run(program: &Path, home: Option<&Path>, args: &[&str], env: &[(&str, &str)]) -> Run {
    let output = output_when_free(program, home, args, env);
    Run {
        status: output.status,
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn output_when_free(
    program: &Path,
    home: Option<&Path>,
    args: &[&str],
    env: &[(&str, &str)],
) -> Output {
    for _ in 1..BUSY_ATTEMPTS {
        match prepare(program, home, args, env).output() {
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                thread::sleep(BUSY_PAUSE)
            }
            started => return started.expect("the built program starts and finishes"),
        }
    }
    prepare(program, home, args, env)
        .output()
        .expect("the built program starts and finishes")
}

fn prepare(program: &Path, home: Option<&Path>, args: &[&str], env: &[(&str, &str)]) -> Command {
    let mut command = Command::new(program);
    command.args(args);
    match home {
        Some(home) => {
            command.env(HOME_VARIABLE, home);
        }
        None => {
            command.env_remove(HOME_VARIABLE);
        }
    }
    for name in HOST_VARIABLES {
        command.env_remove(name);
    }
    command.env("LC_ALL", LANGUAGE);
    for (name, value) in env {
        command.env(name, value);
    }
    command
}
