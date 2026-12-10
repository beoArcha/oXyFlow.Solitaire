//! What the binary runs for `--dev-bridge` and `--dev-script`: the stdin bridge, or a script run.
//! Messages go to `stderr`, and the process exit code tells whether the run had failures.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use crate::cli::Cli;

use super::manifest::ExitReason;
use super::script;
use super::{describe, run};

const STRICT_EXIT_CODE: u8 = 3;

/// Runs the mode the arguments choose and returns the process exit code.
pub fn run_cli(args: &Cli) -> ExitCode {
    #[cfg(feature = "dev-mcp")]
    if args.dev_mcp {
        return run_mcp(args);
    }
    match args.dev_script.as_deref().zip(args.dev_out.as_deref()) {
        Some((scenario, out)) => run_script(args, scenario, out),
        None => run_stdin(args),
    }
}

#[cfg(feature = "dev-mcp")]
fn run_mcp(args: &Cli) -> ExitCode {
    match super::mcp::run(args.seed, args.dev_log.as_deref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            write_stderr(&describe(&error));
            ExitCode::FAILURE
        }
    }
}

fn run_stdin(args: &Cli) -> ExitCode {
    match run(args.seed, args.dev_log.as_deref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            write_stderr(&describe(&error));
            ExitCode::FAILURE
        }
    }
}

fn run_script(args: &Cli, scenario: &Path, out: &Path) -> ExitCode {
    let viewport = args.dev_viewport.map(|size| (size.cols, size.rows));
    match script::run(scenario, out, args.seed, viewport, args.dev_strict) {
        Ok(outcome) => match outcome.exit_reason {
            ExitReason::Ok => ExitCode::SUCCESS,
            ExitReason::CommandErrors => {
                write_stderr(&format!(
                    "{} command(s) failed; the manifest is {}",
                    outcome.errors,
                    outcome.manifest.display()
                ));
                ExitCode::FAILURE
            }
            ExitReason::LintIssues => {
                write_stderr(&format!(
                    "{} layout lint issue(s) under --dev-strict; the manifest is {}",
                    outcome.warnings,
                    outcome.manifest.display()
                ));
                ExitCode::from(STRICT_EXIT_CODE)
            }
        },
        Err(error) => {
            write_stderr(&describe(&error));
            ExitCode::FAILURE
        }
    }
}

fn write_stderr(text: &str) {
    if let Err(write_error) = writeln!(io::stderr(), "{text}") {
        tracing::warn!(%write_error, "stderr cannot be written");
    }
}
