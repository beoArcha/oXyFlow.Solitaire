//! `.mst` music sheet formatting, MIDI compilation, and manifest verification (`cargo xtask mst`).

mod duplicates;
pub mod error;
mod fmt;
mod manifest;
mod piece_id;
mod pipeline;
mod render;
mod scan;
#[cfg(test)]
mod tests;
mod themes;
mod timeline;
mod wav;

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
    Timeline {
        id: String,
        json: bool,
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
        [sub, id] if sub == "timeline" && !id.starts_with("--") => Some(Command::Timeline {
            id: id.clone(),
            json: false,
        }),
        [sub, id, flag] if sub == "timeline" && flag == "--json" && !id.starts_with("--") => {
            Some(Command::Timeline {
                id: id.clone(),
                json: true,
            })
        }
        [sub, flag, id] if sub == "timeline" && flag == "--json" && !id.starts_with("--") => {
            Some(Command::Timeline {
                id: id.clone(),
                json: true,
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
        Command::Timeline { id, json } => run_timeline(root, &id, json),
    }
}

pub fn check(root: &Path) -> Result<(), MstError> {
    let outcome = pipeline::check_report(root)?;
    print_warnings(&outcome.warnings);
    print_diagnostics(&outcome.errors);
    if outcome.errors.is_empty() {
        Ok(())
    } else {
        Err(MstError::Failed {
            count: outcome.errors.len(),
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

fn print_warnings(warnings: &[Diagnostic]) {
    for diag in warnings {
        eprintln!("warning: {diag}");
    }
}

fn run_render(root: &Path, file: &Path, style: Option<&str>) -> Result<(), MstError> {
    let report = render::render_at(root, file, style, true)?;
    render::print_report(root, &report);
    Ok(())
}

fn run_timeline(root: &Path, id: &str, json: bool) -> Result<(), MstError> {
    let timeline = timeline::timeline_for_id(root, id)?;
    if json {
        println!("{}", timeline::format_json(&timeline)?);
    } else {
        print!("{}", timeline::format_table(&timeline));
    }
    Ok(())
}
