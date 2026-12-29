//! The `affected` command: maps changed paths to the workspace packages whose tests they can
//! affect. `select` is pure; only `changed_paths` and `run` touch git and stdout.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use crate::error::XtaskError;
use crate::{CARGO_TOML, METADATA_FILE};

pub const AUDIO: &str = "oxysol-audio";
pub const MCP: &str = "oxysol-mcp";
pub const CORE: &str = "oxysol-core";
pub const MST: &str = "oxysol-mst";
pub const MUSIC: &str = "oxysol-music";
pub const SNAPSHOT: &str = "oxysol-snapshot";
pub const TUI: &str = "oxysol-tui";
pub const ROOT: &str = "oxysol";
pub const XTASK: &str = "xtask";

const AUDIO_ASSETS_PREFIX: &str = "assets/audio/";
const PULL_REQUEST_TEMPLATE: &str = ".github/pull_request_template.md";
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
const ALL_FILE_NAMES: [&str; 4] = [
    CARGO_TOML,
    "Cargo.lock",
    "rust-toolchain.toml",
    "clippy.toml",
];
const ALL_PREFIXES: [&str; 4] = [".cargo/", ".github/", "locales/", "assets/"];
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

pub fn select<'a>(paths: impl IntoIterator<Item = &'a str>) -> Affected {
    let mut direct = BTreeSet::new();
    let mut docs_only = true;
    let mut any = false;
    for path in paths {
        if is_all_trigger(path) {
            return Affected::All;
        }
        any = true;
        docs_only &= is_docs_only(path);
        direct.extend(owners(path).iter().copied());
    }
    if any && docs_only {
        return Affected::DocsOnly;
    }
    Affected::Packages(close_over_dependents(&direct))
}

/// Documentation that no build or test depends on; `docs/site/` is built by the `site` job.
fn is_docs_only(path: &str) -> bool {
    if path.starts_with("docs/site/") {
        return false;
    }
    path.ends_with(".md") || path.starts_with("docs/") || path == "LICENSE"
}

fn is_all_trigger(path: &str) -> bool {
    if path == PULL_REQUEST_TEMPLATE || path.starts_with(AUDIO_ASSETS_PREFIX) {
        return false;
    }
    let file_name = path.rsplit('/').next().unwrap_or(path);
    ALL_FILE_NAMES.contains(&file_name)
        || ALL_PREFIXES.iter().any(|prefix| path.starts_with(prefix))
}

fn is_site_page_source(path: &str) -> bool {
    SITE_PAGE_SOURCES
        .iter()
        .any(|source| path.starts_with(source))
}

fn owners(path: &str) -> &'static [&'static str] {
    if path.starts_with("docs/site/src/") {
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
    match select(paths.iter().map(String::as_str)) {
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
mod tests {
    use super::*;

    fn packages(names: &[&'static str]) -> Affected {
        Affected::Packages(names.iter().copied().collect())
    }

    #[test]
    fn docs_and_markdown_are_docs_only() {
        let paths = [
            "docs/tech/workflow.md",
            "docs/task_list/phase-0.md",
            "README.md",
            "crates/core/README.md",
            "LICENSE",
            ".github/pull_request_template.md",
        ];
        assert_eq!(select(paths), Affected::DocsOnly);
    }

    #[test]
    fn site_sources_select_xtask_and_site_pages_select_xtask() {
        let cases = ["docs/site/src/intro.md", "docs/site/src/SUMMARY.md"];

        for path in cases {
            assert_eq!(select([path]), packages(&[XTASK]), "{path}");
        }
        assert_eq!(select(["docs/site/book.toml"]), packages(&[]));
    }

    #[test]
    fn markdown_mixed_with_code_is_not_docs_only() {
        let paths = ["docs/x.md", "crates/core/src/x.rs"];

        assert_eq!(select(paths), packages(&[CORE, TUI, ROOT]));
    }

    #[test]
    fn markdown_mixed_with_an_unknown_path_selects_nothing() {
        let paths = ["README.md", ".gitignore"];

        assert_eq!(select(paths), packages(&[]));
    }

    #[test]
    fn empty_input_selects_nothing() {
        assert_eq!(select([]), packages(&[]));
    }

    #[test]
    fn metadata_selects_xtask_and_root() {
        assert_eq!(select(["metadata.toml"]), packages(&[XTASK, ROOT]));
    }

    #[test]
    fn core_source_selects_core_tui_and_root() {
        assert_eq!(
            select(["crates/core/src/x.rs"]),
            packages(&[CORE, TUI, ROOT])
        );
    }

    #[test]
    fn audio_source_selects_audio_root_and_xtask() {
        assert_eq!(
            select(["crates/audio/src/engine.rs"]),
            packages(&[AUDIO, ROOT, XTASK])
        );
    }

    #[test]
    fn music_source_selects_music_audio_root_and_xtask() {
        assert_eq!(
            select(["crates/music/src/synth.rs"]),
            packages(&[AUDIO, MUSIC, ROOT, XTASK])
        );
    }

    #[test]
    fn mst_source_selects_mst_only() {
        assert_eq!(select(["crates/mst/src/lib.rs"]), packages(&[MST]));
    }

    #[test]
    fn audio_assets_select_root_and_xtask_only() {
        let cases = [
            "assets/audio/default/style.toml",
            "assets/audio/manifest.toml",
            "assets/audio/music/calm_1.mid",
            "assets/audio/win/drum_roll_1.mid",
        ];

        for path in cases {
            assert_eq!(select([path]), packages(&[ROOT, XTASK]), "{path}");
        }
    }

    #[test]
    fn a_markdown_asset_is_docs_only() {
        let selected = select(["assets/audio/README.md"]);

        assert_eq!(selected, Affected::DocsOnly);
    }

    #[test]
    fn tui_source_selects_tui_and_root() {
        assert_eq!(select(["crates/tui/src/theme.rs"]), packages(&[TUI, ROOT]));
    }

    #[test]
    fn tui_site_page_sources_select_xtask_too() {
        let cases = [
            "crates/tui/src/action.rs",
            "crates/tui/src/app.rs",
            "crates/tui/src/game_ui.rs",
            "crates/tui/src/game_ui/option_ui.rs",
            "crates/tui/src/game_ui/pages/data.rs",
            "crates/tui/src/game_ui/variant_ui.rs",
            "crates/tui/src/i18n/locale.rs",
            "crates/tui/src/input/table/bindings.rs",
            "crates/tui/src/settings.rs",
            "crates/tui/src/settings/waste_key.rs",
            "crates/tui/src/widgets/overlay/help.rs",
            "crates/tui/src/widgets/overlay/help/win.rs",
            "crates/tui/src/widgets/overlay/how_to_play/mod.rs",
            "crates/tui/src/widgets/overlay/mod.rs",
        ];

        for path in cases {
            assert_eq!(select([path]), packages(&[TUI, ROOT, XTASK]), "{path}");
        }
    }

    #[test]
    fn core_site_page_sources_select_tui_root_and_xtask_too() {
        let cases = [
            "crates/core/src/game/options.rs",
            "crates/core/src/games/klondike/family.rs",
            "crates/core/src/variant/names.rs",
            "crates/core/src/variant/options.rs",
        ];

        for path in cases {
            assert_eq!(
                select([path]),
                packages(&[CORE, TUI, ROOT, XTASK]),
                "{path}"
            );
        }
    }

    #[test]
    fn the_limits_of_the_win_levels_select_xtask_too() {
        for path in WIN_LIMITS {
            assert_eq!(
                select([path]),
                packages(&[CORE, TUI, ROOT, XTASK]),
                "{path}"
            );
        }
        assert_eq!(
            select(["crates/core/src/curated/rating.rs"]),
            packages(&[CORE, TUI, ROOT])
        );
    }

    #[test]
    fn snapshot_source_selects_snapshot_root_and_xtask() {
        assert_eq!(
            select(["dev/snapshot/src/lib.rs"]),
            packages(&[SNAPSHOT, ROOT, XTASK])
        );
    }

    #[test]
    fn mcp_source_selects_mcp_only() {
        assert_eq!(select(["dev/mcp-server/src/server.rs"]), packages(&[MCP]));
    }

    #[test]
    fn root_sources_select_root_only() {
        assert_eq!(
            select(["src/lib.rs", "tests/e2e/main.rs"]),
            packages(&[ROOT])
        );
    }

    #[test]
    fn xtask_source_selects_xtask_only() {
        assert_eq!(select(["xtask/src/affected.rs"]), packages(&[XTASK]));
    }

    #[test]
    fn lockfile_selects_every_package() {
        assert_eq!(select(["Cargo.lock"]), Affected::All);
    }

    #[test]
    fn manifests_and_toolchain_select_every_package() {
        for path in [
            "Cargo.toml",
            "crates/core/Cargo.toml",
            "rust-toolchain.toml",
            "clippy.toml",
            ".cargo/config.toml",
        ] {
            assert_eq!(select([path]), Affected::All, "{path}");
        }
    }

    #[test]
    fn workflows_locales_and_assets_select_every_package() {
        for path in [
            ".github/workflows/pr.yml",
            "locales/en-US/common.toml",
            "assets/cards/fronts/international/glyphs/a.svg",
            "assets/themes/dark.toml",
        ] {
            assert_eq!(select([path]), Affected::All, "{path}");
        }
    }

    #[test]
    fn mixed_input_merges_packages() {
        let paths = ["xtask/src/main.rs", "crates/tui/src/lib.rs", "docs/x.md"];
        assert_eq!(select(paths), packages(&[XTASK, TUI, ROOT]));
    }

    #[test]
    fn all_wins_over_other_paths() {
        assert_eq!(select(["docs/x.md", "Cargo.lock"]), Affected::All);
    }
}
