//! `cargo xtask-art scenarios`: builds the dev-bridge binary once and runs `dev/scenarios/*.jsonl`
//! through `--dev-script` across the target viewports.

mod runner;
mod summary;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use runner::{build_dev_binary, print_table, run_one};

use oxysol_tui::widgets::too_small::{MIN_HEIGHT, MIN_WIDTH};

use crate::error::XtaskError;

const SCENARIOS_REL: &str = "dev/scenarios";
const DEFAULT_OUT_REL: &str = "target/scenarios";
const DEFAULT_VIEWPORTS: [Viewport; 4] = [
    Viewport { cols: 80, rows: 24 },
    Viewport {
        cols: 100,
        rows: 30,
    },
    Viewport {
        cols: 120,
        rows: 40,
    },
    Viewport {
        cols: 160,
        rows: 50,
    },
];

#[derive(Debug, thiserror::Error)]
pub enum ScenariosError {
    #[error("cannot read `{path}`")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot start `{program}`")]
    Spawn {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("cannot read output from `{program}`")]
    ReadOutput {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("cannot wait for `{program}`")]
    Wait {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("building `oxysol` with `--features dev-bridge` failed (exit code {code:?})")]
    BuildFailed { code: Option<i32> },
    #[error("cargo output did not report the `oxysol` binary path")]
    ExecutableNotFound,
    #[error("no `.jsonl` scenarios found in `{dir}`")]
    NoScenarios { dir: PathBuf },
    #[error("unknown scenario `{name}`; known scenarios: {known}")]
    UnknownScenario { name: String, known: String },
    #[error("invalid scenario line in `{path}`")]
    Scenario {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("no scenario could run at the requested viewports")]
    NoSupportedViewport,
    #[error("invalid viewport `{value}`; expected <cols>x<rows> with non-zero sizes")]
    InvalidViewport { value: String },
    #[error("invalid manifest `{path}`")]
    Manifest {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("{count} scenario run(s) failed")]
    Failed { count: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
    pub cols: u16,
    pub rows: u16,
}

impl Viewport {
    /// Parses `<cols>x<rows>` with non-zero dimensions.
    pub fn parse(raw: &str) -> Option<Self> {
        let (cols, rows) = raw.split_once('x')?;
        let cols = cols.parse::<u16>().ok().filter(|&n| n > 0)?;
        let rows = rows.parse::<u16>().ok().filter(|&n| n > 0)?;
        Some(Self { cols, rows })
    }

    /// Whether the game takes keys at this size; below its minimum grid it takes none.
    fn is_supported(self) -> bool {
        self.cols >= MIN_WIDTH && self.rows >= MIN_HEIGHT
    }
}

impl fmt::Display for Viewport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.cols, self.rows)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub viewports: Vec<Viewport>,
    pub out_dir: PathBuf,
    pub names: Vec<String>,
    pub strict: bool,
}

pub fn parse_options(flags: &[String]) -> Result<Options, XtaskError> {
    let mut viewports = Vec::new();
    let mut out_dir = None;
    let mut names = Vec::new();
    let mut strict = false;
    let mut after_sep = false;
    let mut index = 0;

    while let Some(arg) = flags.get(index) {
        if !after_sep && arg == "--" {
            after_sep = true;
            index += 1;
            continue;
        }
        if !after_sep && arg == "--viewport" {
            let value = flags.get(index + 1).ok_or_else(crate::usage)?;
            let viewport =
                Viewport::parse(value).ok_or_else(|| ScenariosError::InvalidViewport {
                    value: value.clone(),
                })?;
            if !viewports.contains(&viewport) {
                viewports.push(viewport);
            }
            index += 2;
            continue;
        }
        if !after_sep && arg == "--out" {
            let value = flags.get(index + 1).ok_or_else(crate::usage)?;
            if value.is_empty() {
                return Err(crate::usage());
            }
            out_dir = Some(PathBuf::from(value));
            index += 2;
            continue;
        }
        if !after_sep && arg == "--strict" {
            strict = true;
            index += 1;
            continue;
        }
        if !after_sep && arg.starts_with('-') {
            return Err(crate::usage());
        }
        names.push(arg.clone());
        index += 1;
    }

    if viewports.is_empty() {
        viewports.extend_from_slice(&DEFAULT_VIEWPORTS);
    }
    Ok(Options {
        viewports,
        out_dir: out_dir.unwrap_or_else(|| PathBuf::from(DEFAULT_OUT_REL)),
        names,
        strict,
    })
}

pub fn run(root: &Path, options: &Options) -> Result<(), ScenariosError> {
    let known = discover_scenarios(root)?;
    let selected = select_scenarios(&known, &options.names)?;
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let exe = build_dev_binary(&cargo, root)?;
    let out_base = if options.out_dir.is_absolute() {
        options.out_dir.clone()
    } else {
        root.join(&options.out_dir)
    };

    let mut rows = Vec::new();
    for viewport in &options.viewports {
        for name in &selected {
            if !viewport.is_supported() && opens_entries(root, name)? {
                println!(
                    "skipping {name} at {viewport}: it opens entries by id and the game takes no key below {MIN_WIDTH}x{MIN_HEIGHT}"
                );
                continue;
            }
            rows.push(run_one(
                root,
                &exe,
                &out_base,
                name,
                *viewport,
                options.strict,
            )?);
        }
    }
    if rows.is_empty() {
        return Err(ScenariosError::NoSupportedViewport);
    }

    print_table(&rows);
    let failed = rows.iter().filter(|row| row.errors > 0).count();
    if failed > 0 {
        return Err(ScenariosError::Failed { count: failed });
    }
    Ok(())
}

/// Whether the scenario opens a screen entry by id, which needs the game to take keys: below its
/// minimum grid it takes none, so such a scenario cannot run there. Every other scenario only
/// presses keys, which the game accepts at any size, and keeps its frames of the too-small notice.
fn opens_entries(root: &Path, name: &str) -> Result<bool, ScenariosError> {
    let path = root.join(SCENARIOS_REL).join(format!("{name}.jsonl"));
    let text = fs::read_to_string(&path).map_err(|source| ScenariosError::Io {
        path: path.clone(),
        source,
    })?;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let value: serde_json::Value =
            serde_json::from_str(line).map_err(|source| ScenariosError::Scenario {
                path: path.clone(),
                source,
            })?;
        if value.get("cmd").and_then(|cmd| cmd.as_str()) == Some("action") {
            return Ok(true);
        }
    }
    Ok(false)
}

fn discover_scenarios(root: &Path) -> Result<Vec<String>, ScenariosError> {
    let dir = root.join(SCENARIOS_REL);
    let entries = fs::read_dir(&dir).map_err(|source| ScenariosError::Io {
        path: dir.clone(),
        source,
    })?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| ScenariosError::Io {
            path: dir.clone(),
            source,
        })?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "jsonl")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            names.push(stem.to_owned());
        }
    }
    names.sort();
    if names.is_empty() {
        return Err(ScenariosError::NoScenarios { dir });
    }
    Ok(names)
}

fn select_scenarios(known: &[String], requested: &[String]) -> Result<Vec<String>, ScenariosError> {
    if requested.is_empty() {
        return Ok(known.to_vec());
    }
    let known_set: BTreeSet<&str> = known.iter().map(String::as_str).collect();
    let mut seen = BTreeSet::new();
    let mut selected = Vec::new();
    for name in requested {
        if !known_set.contains(name.as_str()) {
            return Err(ScenariosError::UnknownScenario {
                name: name.clone(),
                known: known.join(", "),
            });
        }
        if seen.insert(name.as_str()) {
            selected.push(name.clone());
        }
    }
    Ok(selected)
}
