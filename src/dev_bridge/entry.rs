//! What the binary runs for `--dev-bridge` and `--dev-script`: the stdin bridge, or a script run.
//! Messages go to `stderr`, and the process exit code tells whether the run had failures.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use crate::cli::Cli;

use super::script;
use super::{BridgeError, run};

/// Runs the mode the arguments choose and returns the process exit code.
pub fn run_cli(args: &Cli) -> ExitCode {
    match args.dev_script.as_deref().zip(args.dev_out.as_deref()) {
        Some((scenario, out)) => run_script(args, scenario, out),
        None => run_stdin(args),
    }
}

fn run_stdin(args: &Cli) -> ExitCode {
    match run(args.seed, args.dev_log.as_deref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            write_stderr(&message_of(&error));
            ExitCode::FAILURE
        }
    }
}

fn run_script(args: &Cli, scenario: &Path, out: &Path) -> ExitCode {
    let viewport = args.dev_viewport.map(|size| (size.cols, size.rows));
    match script::run(scenario, out, args.seed, viewport) {
        Ok(outcome) if outcome.errors == 0 => ExitCode::SUCCESS,
        Ok(outcome) => {
            write_stderr(&format!(
                "{} command(s) failed; the manifest is {}",
                outcome.errors,
                outcome.manifest.display()
            ));
            ExitCode::FAILURE
        }
        Err(error) => {
            write_stderr(&message_of(&error));
            ExitCode::FAILURE
        }
    }
}

fn message_of(error: &BridgeError) -> String {
    use std::error::Error as _;

    match error.source() {
        Some(source) => format!("{error}: {source}"),
        None => error.to_string(),
    }
}

fn write_stderr(text: &str) {
    if let Err(write_error) = writeln!(io::stderr(), "{text}") {
        tracing::warn!(%write_error, "stderr cannot be written");
    }
}
