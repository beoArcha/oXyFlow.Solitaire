//! Architecture boundary tests.
//!
//! Validates dependency boundaries and engine purity across workspace crates.
//! The rules live as data in `rules.rs`; this file only runs them.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a helper that cannot read its fixture fails the test that asked for it; \
              the test harness reports the failure per test"
)]

mod code_view;
mod manifest;
mod rules;
mod source;

use manifest::{
    check_manifest, check_manifest_rule, manifest_path, manifest_table, manifest_text,
    workspace_manifests,
};
use std::path::{Path, PathBuf};

use rules::{
    KNOWN_CFG_TEST_MOD_VIOLATIONS, MANIFEST_RULES, RAW_COLOR_EXEMPT_FILES, SOURCE_RULES, SourceRule,
};
use source::{check_source, pattern_line, rule_files, source_text};

fn source_rule(path: &str) -> &'static SourceRule {
    let message = format!("no source rule row for {path}");
    SOURCE_RULES
        .iter()
        .find(|rule| rule.path == path)
        .expect(&message)
}

#[test]
fn every_workspace_crate_has_a_manifest_rule() {
    let mut declared = workspace_manifests();
    declared.sort();
    let mut rows: Vec<&str> = MANIFEST_RULES.iter().map(|rule| rule.manifest).collect();
    rows.sort();
    assert_eq!(
        declared, rows,
        "every workspace crate needs a manifest rule row, and every row a workspace crate"
    );
}

#[test]
fn every_manifest_rule_holds() {
    for rule in &MANIFEST_RULES {
        check_manifest_rule(rule);
    }
}

#[test]
fn every_source_rule_holds() {
    for rule in &SOURCE_RULES {
        check_source(rule);
    }
}

#[test]
fn core_dependencies_contain_only_serde_and_thiserror() {
    check_manifest("crates/core/Cargo.toml");
}

#[test]
fn tui_dependencies_contain_no_disallowed_crates() {
    check_manifest("crates/tui/Cargo.toml");
}

#[test]
fn music_dependencies_contain_only_midly_serde_and_thiserror() {
    check_manifest("crates/music/Cargo.toml");
}

#[test]
fn audio_dependencies_contain_only_allowed_crates() {
    check_manifest("crates/audio/Cargo.toml");
}

#[test]
fn mst_dependencies_contain_only_oxysol_music_midly_and_thiserror() {
    check_manifest("crates/mst/Cargo.toml");
}

#[test]
fn core_and_tui_do_not_depend_on_music_or_audio() {
    check_manifest("crates/core/Cargo.toml");
    check_manifest("crates/tui/Cargo.toml");
}

#[test]
fn root_does_not_depend_on_cpal_or_runtime_music() {
    check_manifest("Cargo.toml");
}

#[test]
fn game_packages_do_not_depend_on_mst() {
    for member in [
        "Cargo.toml",
        "crates/audio/Cargo.toml",
        "crates/core/Cargo.toml",
        "crates/music/Cargo.toml",
        "crates/tui/Cargo.toml",
    ] {
        check_manifest(member);
    }
}

fn module_base_dir(file: &Path) -> PathBuf {
    let name = file
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let parent = file.parent().unwrap_or(Path::new(""));
    if matches!(name, "mod.rs" | "lib.rs" | "main.rs") {
        parent.to_path_buf()
    } else {
        parent.join(
            file.file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or_default(),
        )
    }
}

#[test]
fn cfg_test_mod_declarations_point_to_test_files() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut violators = Vec::new();
    for rule in &SOURCE_RULES {
        for file in rule_files(rule) {
            for (name, path_attr) in code_view::cfg_test_mod_declarations(&source_text(&file)) {
                let conventional = if let Some(rel) = &path_attr {
                    let candidate = file.parent().unwrap_or(Path::new("")).join(rel);
                    candidate.exists() && code_view::is_test_file(&candidate)
                } else {
                    let base = module_base_dir(&file);
                    [
                        base.join(format!("{name}.rs")),
                        base.join(&name).join("mod.rs"),
                    ]
                    .iter()
                    .any(|candidate| candidate.exists() && code_view::is_test_file(candidate))
                };
                if !conventional {
                    let relative = file
                        .strip_prefix(manifest_dir)
                        .unwrap_or(&file)
                        .display()
                        .to_string()
                        .replace('\\', "/");
                    violators.push(format!("{relative}: mod {name};"));
                }
            }
        }
    }
    violators.sort();
    violators.dedup();
    let mut known: Vec<String> = KNOWN_CFG_TEST_MOD_VIOLATIONS
        .iter()
        .map(|violation| violation.to_string())
        .collect();
    known.sort();
    assert_eq!(
        violators, known,
        "every #[cfg(test)] mod declaration must point to a test file (tests.rs, *_tests.rs, \
         under tests/ or test_support/); add to KNOWN_CFG_TEST_MOD_VIOLATIONS only for a \
         reported, accepted exception"
    );
}

#[test]
fn core_source_contains_no_io_time_process_or_printing() {
    check_source(source_rule("crates/core/src"));
}

#[test]
fn music_source_contains_no_io_time_process_or_printing() {
    check_source(source_rule("crates/music/src"));
}

#[test]
fn mst_source_contains_no_io_time_process_or_printing() {
    check_source(source_rule("crates/mst/src"));
}

#[test]
fn audio_source_contains_no_io_fs_env_net_process_or_printing() {
    check_source(source_rule("crates/audio/src"));
}

#[test]
fn tui_source_contains_no_files_network_process_or_printing() {
    check_source(source_rule("crates/tui/src"));
}

#[test]
fn snapshot_source_contains_no_files_network_process_or_printing() {
    check_source(source_rule("dev/snapshot/src"));
}

#[test]
fn mcp_source_knows_no_game_crate() {
    check_source(source_rule("dev/mcp-server/src"));
}

fn relative_to_manifest(file: &Path) -> String {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    file.strip_prefix(manifest_dir)
        .unwrap_or(file)
        .display()
        .to_string()
        .replace('\\', "/")
}

fn line_has_color_ctor(line: &str) -> bool {
    let mut rest = line;
    while let Some(at) = rest.find("Color::") {
        let before = rest[..at].chars().last();
        if !before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            return true;
        }
        rest = &rest[at + "Color::".len()..];
    }
    false
}

#[test]
fn no_raw_colors_outside_theme_in_tui() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (exempt, _reason) in &RAW_COLOR_EXEMPT_FILES {
        assert!(
            manifest_dir.join(exempt).exists(),
            "raw-color exempt file {exempt} no longer exists; update RAW_COLOR_EXEMPT_FILES"
        );
    }
    for file in rule_files(source_rule("crates/tui/src")) {
        if code_view::is_test_file(&file) {
            continue;
        }
        let relative = relative_to_manifest(&file);
        if relative.starts_with("crates/tui/src/theme/")
            || relative == "crates/tui/src/widgets/language_picker/draw.rs"
            || RAW_COLOR_EXEMPT_FILES
                .iter()
                .any(|(path, _)| *path == relative)
        {
            continue;
        }
        let view = code_view::code_view(&source_text(&file));
        for (index, line) in view.lines().enumerate() {
            assert!(
                !line_has_color_ctor(line),
                "{relative}:{}: raw `Color::` outside theme tokens (exempt only: {})",
                index + 1,
                RAW_COLOR_EXEMPT_FILES
                    .iter()
                    .map(|(path, _)| *path)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
}

#[test]
fn tui_never_calls_oxysol_core_deal_directly() {
    for file in rule_files(source_rule("crates/tui/src")) {
        if code_view::is_test_file(&file) {
            continue;
        }
        let relative = relative_to_manifest(&file);
        let view = code_view::code_view(&source_text(&file));
        let line = pattern_line(&view, "oxysol_core::deal");
        assert!(
            line == 0,
            "{relative}:{line}: direct `oxysol_core::deal` call; deal only through Session"
        );
        let compact = code_view::compact_code_view(&view);
        for needle in ["deal(", "deal_with("] {
            let mut rest = &compact[..];
            while let Some(at) = rest.find(needle) {
                let before = rest[..at].chars().last();
                let path_or_method = matches!(before, Some('.' | ':'))
                    || before.is_some_and(|c| c.is_alphanumeric() || c == '_');
                let fn_def = rest[..at].trim_end().ends_with("fn");
                let upto = rest.as_ptr() as usize - compact.as_ptr() as usize + at;
                let line_no = compact[..upto].matches('\n').count() + 1;
                assert!(
                    path_or_method || fn_def,
                    "{relative}:{line_no}: bare `{needle}` call; deal only through Session and the tui Query"
                );
                rest = &rest[at + needle.len()..];
            }
        }
    }
}

#[test]
fn core_lib_does_not_contain_pub_mod_games() {
    check_source(source_rule("crates/core/src/lib.rs"));
}

#[test]
fn rusqlite_is_declared_only_by_the_root_package() {
    check_manifest("Cargo.toml");
    let root = manifest_table("Cargo.toml");
    assert!(
        manifest::declares(
            root.get("workspace").and_then(|w| w.get("dependencies")),
            "rusqlite"
        ),
        "rusqlite must be a workspace dependency"
    );
    for member in [
        "crates/audio/Cargo.toml",
        "crates/core/Cargo.toml",
        "crates/mst/Cargo.toml",
        "crates/music/Cargo.toml",
        "crates/tui/Cargo.toml",
        "dev/mcp-server/Cargo.toml",
        "dev/snapshot/Cargo.toml",
        "xtask/Cargo.toml",
    ] {
        assert!(
            !manifest_text(member).contains("rusqlite"),
            "{member} must not mention rusqlite"
        );
    }
}

#[test]
fn main_installs_the_panic_hook_before_the_terminal_starts() {
    let main = code_view::code_view(&source_text(&manifest_path("src/main.rs")));
    let hook = main.find("panic_hook::install(");
    let run = main.find("oxysol_tui::run(");
    assert!(hook.is_some(), "src/main.rs must install the panic hook");
    assert!(run.is_some(), "src/main.rs must call oxysol_tui::run");
    assert!(
        hook < run,
        "the panic hook must be installed before oxysol_tui::run"
    );
}

#[test]
fn snapshot_depends_on_no_project_package_and_only_allowed_crates() {
    check_manifest("dev/snapshot/Cargo.toml");
}

#[test]
fn mcp_depends_on_no_project_package_and_only_allowed_crates() {
    check_manifest("dev/mcp-server/Cargo.toml");
}

#[test]
fn product_packages_do_not_depend_on_dev_tooling() {
    for member in [
        "crates/audio/Cargo.toml",
        "crates/core/Cargo.toml",
        "crates/mst/Cargo.toml",
        "crates/music/Cargo.toml",
        "crates/tui/Cargo.toml",
        "Cargo.toml",
        "xtask/Cargo.toml",
    ] {
        check_manifest(member);
    }
    let root = manifest_table("Cargo.toml");
    let default_features = root
        .get("features")
        .and_then(|features| features.get("default"))
        .and_then(toml::Value::as_array);
    assert!(
        default_features.is_some_and(|arr| !arr.iter().any(|value| matches!(
            value.as_str(),
            Some("dev-bridge" | "dev-mcp" | "oxysol-snapshot" | "oxysol-mcp")
        ))),
        "Cargo.toml default features must not enable dev-bridge, dev-mcp, oxysol-snapshot, or oxysol-mcp"
    );
}

#[test]
fn the_binary_uses_the_console_subsystem_and_no_console_api() {
    check_source(source_rule("src"));
}
