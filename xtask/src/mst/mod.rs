//! `.mst` music sheet formatting, MIDI compilation, and manifest verification (`cargo xtask mst`).

pub mod error;
mod fmt;
mod legacy;
mod manifest;
mod pipeline;
mod scan;
#[cfg(test)]
mod tests;

use std::path::Path;

pub use error::{Diagnostic, MstError};

/// Subcommands of `cargo xtask mst`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Fmt { check: bool },
    Build,
    Check,
}

/// Parses arguments after `mst` into a [`Command`].
pub fn parse_command(flags: &[String]) -> Option<Command> {
    match flags {
        [sub] if sub == "fmt" => Some(Command::Fmt { check: false }),
        [sub, flag] if sub == "fmt" && flag == "--check" => Some(Command::Fmt { check: true }),
        [sub] if sub == "build" => Some(Command::Build),
        [sub] if sub == "check" => Some(Command::Check),
        _ => None,
    }
}

/// Executes a `cargo xtask mst` subcommand against the workspace at `root`.
pub fn run(root: &Path, command: Command) -> Result<(), MstError> {
    match command {
        Command::Fmt { check } => run_fmt(root, check),
        Command::Build => run_build(root),
        Command::Check => check(root),
    }
}

/// Verifies `.mst` formatting, rules, compiled `.mid` bytes, hashes, manifest, and orphans.
pub fn check(root: &Path) -> Result<(), MstError> {
    let diagnostics = pipeline::check_at(root)?;
    print_diagnostics(&diagnostics);
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(MstError::Failed {
            count: diagnostics.len(),
        })
    }
}

fn run_fmt(root: &Path, check_only: bool) -> Result<(), MstError> {
    let outcome = fmt::fmt_at(root, check_only)?;
    print_diagnostics(&outcome.diagnostics);
    if check_only {
        for path in &outcome.unformatted {
            eprintln!("{path}:1:1: sheet is not formatted; run `cargo xtask mst fmt`");
        }
    } else {
        for path in &outcome.unformatted {
            println!("formatted {path}");
        }
    }
    if !outcome.diagnostics.is_empty() {
        return Err(MstError::Failed {
            count: outcome.diagnostics.len(),
        });
    }
    if check_only && !outcome.unformatted.is_empty() {
        return Err(MstError::Unformatted {
            count: outcome.unformatted.len(),
        });
    }
    Ok(())
}

fn run_build(root: &Path) -> Result<(), MstError> {
    let outcome = pipeline::build_at(root)?;
    print_diagnostics(&outcome.diagnostics);
    if !outcome.diagnostics.is_empty() {
        return Err(MstError::Failed {
            count: outcome.diagnostics.len(),
        });
    }
    println!(
        "mst build complete ({} file(s) updated)",
        outcome.written_files
    );
    Ok(())
}

fn print_diagnostics(diagnostics: &[Diagnostic]) {
    for diag in diagnostics {
        eprintln!("{diag}");
    }
}
