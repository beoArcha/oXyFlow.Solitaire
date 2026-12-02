//! `.mst` music sheet formatting, MIDI compilation, and manifest verification (`cargo xtask mst`).

mod duplicates;
pub mod error;
mod fmt;
mod manifest;
mod pipeline;
mod render;
mod scan;
#[cfg(test)]
mod tests;
mod wav;

use std::env;
use std::path::{Path, PathBuf};

pub use error::{Diagnostic, MstError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Fmt {
        check: bool,
    },
    Build,
    Check,
    Render {
        file: PathBuf,
        style: Option<String>,
    },
}

pub fn parse_command(flags: &[String]) -> Option<Command> {
    match flags {
        [sub] if sub == "fmt" => Some(Command::Fmt { check: false }),
        [sub, flag] if sub == "fmt" && flag == "--check" => Some(Command::Fmt { check: true }),
        [sub] if sub == "build" => Some(Command::Build),
        [sub] if sub == "check" => Some(Command::Check),
        [sub, file] if sub == "render" && !file.starts_with("--") => Some(Command::Render {
            file: PathBuf::from(file),
            style: None,
        }),
        [sub, file, flag, style]
            if sub == "render"
                && flag == "--style"
                && !file.starts_with("--")
                && !style.starts_with("--") =>
        {
            Some(Command::Render {
                file: PathBuf::from(file),
                style: Some(style.clone()),
            })
        }
        [sub, flag, style, file]
            if sub == "render"
                && flag == "--style"
                && !style.starts_with("--")
                && !file.starts_with("--") =>
        {
            Some(Command::Render {
                file: PathBuf::from(file),
                style: Some(style.clone()),
            })
        }
        _ => None,
    }
}

pub fn run(root: &Path, command: Command) -> Result<(), MstError> {
    match command {
        Command::Fmt { check } => run_fmt(root, check),
        Command::Build => run_build(root),
        Command::Check => check(root),
        Command::Render { file, style } => run_render(root, &file, style.as_deref()),
    }
}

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

fn run_render(root: &Path, file: &Path, style: Option<&str>) -> Result<(), MstError> {
    let resolved = if file.is_relative() && !root.join(file).exists() && file.exists() {
        env::current_dir()
            .map(|cwd| cwd.join(file))
            .unwrap_or_else(|_| file.to_path_buf())
    } else {
        file.to_path_buf()
    };
    let report = render::render_at(root, &resolved, style, true)?;
    render::print_report(root, &report);
    Ok(())
}
