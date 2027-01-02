use super::{AUDIO, Affected, CORE, MCP, MST, MUSIC, ROOT, SNAPSHOT, TUI, WIN_LIMITS, XTASK};

fn select<'a>(paths: impl IntoIterator<Item = &'a str>) -> Affected {
    super::select(paths).expect("embedded docs-only rules are valid JSON")
}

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
fn docs_read_by_rust_tests_are_not_docs_only() {
    assert_eq!(
        select(["docs/tech/curated-seeds.md"]),
        packages(&[CORE, TUI, ROOT])
    );
    assert_eq!(select(["dev/scenarios/README.md"]), packages(&[XTASK]));
    for path in [
        "assets/fonts/NOTICE.md",
        "assets/snapshot/guide.md",
        "assets/snapshot/rules/klondike.md",
    ] {
        assert_eq!(select([path]), Affected::All, "{path}");
    }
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
        "assets/audio/music/calm_001.mid",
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
