//! The `check` command: runs the quality gates in order and stops at the first failing step.
//! Every run writes `target/check-result.txt` (see `check_result`), pass or fail.

use std::env;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::affected::{self, Affected, ROOT, XTASK};
use crate::check_capture;
use crate::check_result::{self, StepLog};
use crate::error::XtaskError;
use crate::{docs, lint, mst, sync_metadata};

mod bridge;

const ART: &str = "xtask/art";

pub enum Mode {
    Full,
    Quick,
    Pr(String),
}

impl Mode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Quick => "quick",
            Self::Pr(_) => "pr",
        }
    }
}

pub fn workspace_root() -> Result<PathBuf, XtaskError> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or(XtaskError::WorkspaceRoot)
}

pub fn run(mode: Mode) -> Result<(), XtaskError> {
    let root = workspace_root()?;
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let mut runner = Runner {
        cargo: &cargo,
        root: &root,
        log: StepLog::default(),
    };
    let outcome = runner.gates(&mode);
    let failure = outcome.as_ref().err().map(ToString::to_string);
    let written = check_result::commit_id(&root).and_then(|commit| {
        let result = runner.log.into_result(commit, mode.label(), failure);
        check_result::save(&root, &result)
    });
    match (outcome, written) {
        (Ok(()), Ok(())) => {
            println!("check passed");
            Ok(())
        }
        (Err(err), Ok(())) => Err(err),
        (Ok(()), Err(err)) => Err(err.into()),
        (Err(err), Err(write)) => {
            eprintln!("error: cannot write the check result file: {write}");
            Err(err)
        }
    }
}

struct Runner<'a> {
    cargo: &'a str,
    root: &'a Path,
    log: StepLog,
}

impl Runner<'_> {
    fn gates(&mut self, mode: &Mode) -> Result<(), XtaskError> {
        match mode {
            Mode::Pr(base) => {
                let paths = affected::changed_paths(self.root, base)?;
                let affected = affected::select(paths.iter().map(String::as_str))?;
                if affected == Affected::DocsOnly {
                    println!("==> only documentation changed since {base}");
                    return self.docs();
                }
                self.static_gates()?;
                self.pr_tests(base, affected)
            }
            Mode::Full => {
                self.static_gates()?;
                self.run_cargo("test", &["test", "--workspace", "--features", ART])?;
                self.dev_bridge_check()?;
                self.in_process("sync-metadata", || {
                    println!("==> sync-metadata --check");
                    Ok(sync_metadata::run(true)?)
                })
            }
            Mode::Quick => {
                self.static_gates()?;
                self.quick_tests()?;
                self.dev_bridge_check()
            }
        }
    }

    fn static_gates(&mut self) -> Result<(), XtaskError> {
        let root = self.root;
        self.run_cargo("fmt", &["fmt", "--all", "--", "--check"])?;
        self.in_process("mst", || {
            println!("==> mst check");
            Ok(mst::check(root)?)
        })?;
        self.run_cargo(
            "clippy",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--features",
                ART,
                "--",
                "-D",
                "warnings",
            ],
        )?;
        self.run_cargo(
            "tui-check",
            &["check", "-p", affected::TUI, "--all-targets"],
        )?;
        self.in_process("lint", || {
            println!("==> lint");
            lint::run(root)
        })
    }

    fn docs(&mut self) -> Result<(), XtaskError> {
        let root = self.root;
        self.in_process("docs", || {
            println!("==> docs");
            docs::run(root)
        })
    }

    fn quick_tests(&mut self) -> Result<(), XtaskError> {
        self.run_cargo(
            "test",
            &["test", "--workspace", "--features", ART, "--tests"],
        )
    }

    fn ci_only_tests(&mut self) -> Result<(), XtaskError> {
        self.run_cargo(
            "test",
            &[
                "test",
                "--workspace",
                "--features",
                ART,
                "--test",
                "architecture",
                "--test",
                "e2e",
            ],
        )
    }

    fn dev_bridge_check(&mut self) -> Result<(), XtaskError> {
        self.run_cargo_checked("mcp", &bridge::mcp_args(), Some(bridge::MCP_TESTS))?;
        self.run_cargo_checked("dev-bridge", &bridge::args(), Some(bridge::TESTS))?;
        self.mcp_live_check()
    }

    /// Builds the game and runs the `oxysol-mcp` tests that drive the real program, for a change
    /// that does not touch the game's own bridge tests.
    fn mcp_live_check(&mut self) -> Result<(), XtaskError> {
        self.run_cargo("mcp-build", &bridge::build_args())?;
        let program = bridge::game_program(self.root);
        self.run_cargo_checked_env(
            "dev-mcp-live",
            &bridge::live_args(),
            Some(bridge::LIVE_TESTS),
            &[("OXYSOL_GAME", program.as_path())],
        )
    }

    fn pr_tests(&mut self, base: &str, affected: Affected) -> Result<(), XtaskError> {
        match affected {
            Affected::DocsOnly => self.docs(),
            Affected::All => {
                println!("==> every package is affected by changes since {base}");
                self.quick_tests()?;
                self.dev_bridge_check()
            }
            Affected::Packages(packages) => {
                println!("==> affected packages since {base}: {packages:?}");
                self.ci_only_tests()?;
                for package in &packages {
                    self.package_tests(package)?;
                }
                if packages.contains(ROOT) {
                    self.dev_bridge_check()?;
                } else if packages.contains(affected::MCP) {
                    self.mcp_live_check()?;
                }
                Ok(())
            }
        }
    }

    fn package_tests(&mut self, package: &str) -> Result<(), XtaskError> {
        self.run_cargo("test", &package_test_args(package))
    }

    fn run_cargo(&mut self, step: &'static str, args: &[&str]) -> Result<(), XtaskError> {
        self.run_cargo_checked(step, args, None)
    }

    fn run_cargo_checked(
        &mut self,
        step: &'static str,
        args: &[&str],
        expected: Option<usize>,
    ) -> Result<(), XtaskError> {
        self.run_cargo_checked_env(step, args, expected, &[])
    }

    /// Checks the exit code and, when `expected` is set, that the last lines report at least that
    /// many passed tests: a filter that matches nothing exits successfully.
    fn run_cargo_checked_env(
        &mut self,
        step: &'static str,
        args: &[&str],
        expected: Option<usize>,
        envs: &[(&str, &Path)],
    ) -> Result<(), XtaskError> {
        println!("==> {step}: cargo {}", args.join(" "));
        let started = Instant::now();
        let captured = check_capture::run_cargo_with_env(self.cargo, self.root, args, envs)?;
        let ran = bridge::count_passed(&captured.tail);
        let too_few = expected.filter(|expected| ran < *expected);
        let mut tail = captured.tail;
        if let Some(expected) = too_few {
            let message = format!("{step}: {ran} tests ran, at least {expected} expected");
            eprintln!("==> {message}");
            tail.push(message);
        }
        let passed = captured.passed && too_few.is_none();
        self.log.record(step, passed, started.elapsed(), tail);
        if passed {
            return Ok(());
        }
        Err(XtaskError::StepFailed {
            step,
            code: captured.code.filter(|_| !captured.passed),
        })
    }

    fn in_process(
        &mut self,
        step: &'static str,
        body: impl FnOnce() -> Result<(), XtaskError>,
    ) -> Result<(), XtaskError> {
        let started = Instant::now();
        let outcome = body();
        self.log
            .record(step, outcome.is_ok(), started.elapsed(), Vec::new());
        outcome
    }
}

/// The root package gets only the tests CI has not run yet; `oxysol-audio` needs `device`, or a
/// change to that crate alone would never run the `Player` tests. `oxysol-tui` needs `dev`, which
/// the workspace run gets through `xtask/art` but a single package does not; it runs once here,
/// because the bridge step no longer repeats it.
fn package_test_args(package: &str) -> Vec<&str> {
    let mut args = vec!["test", "-p", package];
    if package == ROOT {
        args.extend(["--lib", "--bins", "--test", "integration"]);
        return args;
    }
    if package == XTASK {
        args.extend(["--features", "art"]);
    } else if package == affected::AUDIO {
        args.extend(["--features", "device"]);
    } else if package == affected::TUI {
        args.extend(["--features", "dev"]);
    }
    args.push("--tests");
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_is_tested_with_the_device_feature() {
        assert_eq!(
            package_test_args(affected::AUDIO),
            [
                "test",
                "-p",
                "oxysol-audio",
                "--features",
                "device",
                "--tests"
            ]
        );
    }

    #[test]
    fn core_is_tested_with_plain_arguments() {
        let args = package_test_args(affected::CORE);

        assert_eq!(args, ["test", "-p", "oxysol-core", "--tests"]);
    }

    #[test]
    fn xtask_is_tested_with_the_art_feature() {
        let args = package_test_args(XTASK);

        assert_eq!(
            args,
            ["test", "-p", "xtask", "--features", "art", "--tests"]
        );
    }

    #[test]
    fn the_root_package_is_tested_as_lib_bins_and_integration_only() {
        let args = package_test_args(ROOT);

        assert_eq!(
            args,
            [
                "test",
                "-p",
                "oxysol",
                "--lib",
                "--bins",
                "--test",
                "integration"
            ]
        );
    }

    #[test]
    fn mcp_is_tested_with_every_test_target() {
        assert_eq!(
            package_test_args(affected::MCP),
            ["test", "-p", "oxysol-mcp", "--tests"]
        );
    }

    #[test]
    fn tui_is_tested_once_with_dev() {
        assert_eq!(
            package_test_args(affected::TUI),
            ["test", "-p", "oxysol-tui", "--features", "dev", "--tests"]
        );
    }
}
