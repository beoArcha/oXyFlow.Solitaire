//! The `affected` command: maps changed paths to the workspace packages whose tests they can
//! affect. `select` is pure; only `changed_paths` and `run` touch git and stdout.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::METADATA_FILE;
use crate::error::XtaskError;

pub const AUDIO: &str = "oxysol-audio";
pub const MCP: &str = "oxysol-mcp";
pub const CORE: &str = "oxysol-core";
pub const MST: &str = "oxysol-mst";
pub const MUSIC: &str = "oxysol-music";
pub const SNAPSHOT: &str = "oxysol-snapshot";
pub const TUI: &str = "oxysol-tui";
pub const ROOT: &str = "oxysol";
pub const XTASK: &str = "xtask";

const RULES_JSON: &str = include_str!("../../.github/actions/detect-docs-only/docs-only.json");
const AUDIO_ASSETS_PREFIX: &str = "assets/audio/";
const CURATED_SEEDS_REPORT: &str = "docs/tech/curated-seeds.md";
const SCENARIOS_README: &str = "dev/scenarios/README.md";
/// TUI and core files whose change can change the generated site pages: the help window and its
/// key sections, the key table and displayed key names, action and screen labels, the screen list,
/// the default settings the controls page describes, the game families, variants, rule options and
/// their interface texts. `xtask` holds the test that catches a stale committed page.
const SITE_PAGE_SOURCES: [&str; 15] = [
    "crates/core/src/game/",
    "crates/core/src/games/",
    "crates/core/src/variant/",
    "crates/tui/src/action.rs",
    "crates/tui/src/app.rs",
    "crates/tui/src/game_ui.rs",
    "crates/tui/src/game_ui/",
    "crates/tui/src/i18n/",
    "crates/tui/src/input/",
    "crates/tui/src/settings.rs",
    "crates/tui/src/settings/waste_key.rs",
    "crates/tui/src/widgets/overlay/help.rs",
    "crates/tui/src/widgets/overlay/help/",
    "crates/tui/src/widgets/overlay/how_to_play/",
    "crates/tui/src/widgets/overlay/mod.rs",
];
/// The limits of the levels of a win. `xtask` holds the test that compares the two files.
const WIN_LIMITS: [&str; 2] = [
    "crates/core/src/curated/limits.toml",
    "crates/core/src/curated/limits.rs",
];
#[derive(Debug, Deserialize)]
struct PathRules {
    all_file_names: Vec<String>,
    all_prefixes: Vec<String>,
    all_exempt_files: Vec<String>,
    all_exempt_prefixes: Vec<String>,
    include_prefixes: Vec<String>,
    include_suffixes: Vec<String>,
    include_files: Vec<String>,
    exclude_prefixes: Vec<String>,
    exclude_files: Vec<String>,
}

fn path_rules() -> Result<&'static PathRules, XtaskError> {
    static RULES: OnceLock<PathRules> = OnceLock::new();
    if let Some(rules) = RULES.get() {
        return Ok(rules);
    }
    let parsed: PathRules =
        serde_json::from_str(RULES_JSON).map_err(|source| XtaskError::DocsOnlyRules { source })?;
    Ok(RULES.get_or_init(|| parsed))
}
const DEPENDENTS: [(&str, &[&str]); 9] = [
    (AUDIO, &[ROOT, XTASK]),
    (CORE, &[TUI, ROOT]),
    (MST, &[]),
    (MUSIC, &[AUDIO, ROOT, XTASK]),
    (SNAPSHOT, &[ROOT, XTASK]),
    (MCP, &[]),
    (TUI, &[ROOT]),
    (ROOT, &[]),
    (XTASK, &[]),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Affected {
    All,
    DocsOnly,
    Packages(BTreeSet<&'static str>),
}

pub fn select<'a>(paths: impl IntoIterator<Item = &'a str>) -> Result<Affected, XtaskError> {
    let rules = path_rules()?;
    let mut direct = BTreeSet::new();
    let mut docs_only = true;
    let mut any = false;
    for path in paths {
        if is_all_trigger(rules, path) {
            return Ok(Affected::All);
        }
        any = true;
        docs_only &= is_docs_only(rules, path);
        direct.extend(owners(path).iter().copied());
    }
    if any && docs_only {
        return Ok(Affected::DocsOnly);
    }
    Ok(Affected::Packages(close_over_dependents(&direct)))
}

/// Documentation that no build or test depends on; `docs/site/` and files read by Rust tests are excluded.
fn is_docs_only(rules: &PathRules, path: &str) -> bool {
    if rules.exclude_files.iter().any(|entry| entry == path)
        || rules
            .exclude_prefixes
            .iter()
            .any(|prefix| path.starts_with(prefix.as_str()))
    {
        return false;
    }
    rules.include_files.iter().any(|entry| entry == path)
        || rules
            .include_prefixes
            .iter()
            .any(|prefix| path.starts_with(prefix.as_str()))
        || rules
            .include_suffixes
            .iter()
            .any(|suffix| path.ends_with(suffix.as_str()))
}

fn is_all_trigger(rules: &PathRules, path: &str) -> bool {
    if rules.all_exempt_files.iter().any(|entry| entry == path)
        || rules
            .all_exempt_prefixes
            .iter()
            .any(|prefix| path.starts_with(prefix.as_str()))
    {
        return false;
    }
    let file_name = path.rsplit('/').next().unwrap_or(path);
    rules.all_file_names.iter().any(|entry| entry == file_name)
        || rules
            .all_prefixes
            .iter()
            .any(|prefix| path.starts_with(prefix.as_str()))
}

fn is_site_page_source(path: &str) -> bool {
    SITE_PAGE_SOURCES
        .iter()
        .any(|source| path.starts_with(source))
}

fn owners(path: &str) -> &'static [&'static str] {
    if path.starts_with("docs/site/src/") {
        &[XTASK]
    } else if path == CURATED_SEEDS_REPORT {
        &[CORE]
    } else if path == SCENARIOS_README {
        &[XTASK]
    } else if path.starts_with("docs/") || path.ends_with(".md") {
        &[]
    } else if path == METADATA_FILE || path.starts_with(AUDIO_ASSETS_PREFIX) {
        &[XTASK, ROOT]
    } else if path.starts_with("crates/audio/") {
        &[AUDIO]
    } else if path.starts_with("crates/core/") {
        if is_site_page_source(path) || WIN_LIMITS.contains(&path) {
            &[CORE, XTASK]
        } else {
            &[CORE]
        }
    } else if path.starts_with("crates/mst/") {
        &[MST]
    } else if path.starts_with("crates/music/") {
        &[MUSIC]
    } else if path.starts_with("crates/tui/") {
        if is_site_page_source(path) {
            &[TUI, XTASK]
        } else {
            &[TUI]
        }
    } else if path.starts_with("dev/snapshot/") {
        &[SNAPSHOT]
    } else if path.starts_with("dev/mcp-server/") {
        &[MCP]
    } else if path.starts_with("src/") || path.starts_with("tests/") {
        &[ROOT]
    } else if path.starts_with("xtask/") {
        &[XTASK]
    } else {
        &[]
    }
}

fn close_over_dependents(direct: &BTreeSet<&'static str>) -> BTreeSet<&'static str> {
    let mut closed = direct.clone();
    for (package, dependents) in DEPENDENTS {
        if direct.contains(package) {
            closed.extend(dependents.iter().copied());
        }
    }
    closed
}

pub fn changed_paths(root: &Path, base: &str) -> Result<Vec<String>, XtaskError> {
    let range = format!("{base}...HEAD");
    let output = Command::new("git")
        .args(["diff", "--name-only", range.as_str()])
        .current_dir(root)
        .output()
        .map_err(|source| XtaskError::Spawn {
            program: "git".to_owned(),
            source,
        })?;
    if !output.status.success() {
        return Err(XtaskError::GitDiff {
            base: base.to_owned(),
            code: output.status.code(),
        });
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

pub fn run(root: &Path, base: &str) -> Result<(), XtaskError> {
    let paths = changed_paths(root, base)?;
    match select(paths.iter().map(String::as_str))? {
        Affected::All => println!("*"),
        Affected::DocsOnly => println!("docs"),
        Affected::Packages(packages) => {
            for package in packages {
                println!("{package}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "affected/tests.rs"]
mod tests;
