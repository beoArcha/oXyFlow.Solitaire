use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::json::parse;
use super::summary::{CargoLine, extract_cargo_line, parse_manifest};
use super::{ScenariosError, Viewport, discover_scenarios, parse_options, select_scenarios};
use crate::check::workspace_root;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn default_options_cover_four_viewports_and_target_scenarios() {
    let options = parse_options(&[]).expect("default flags");
    assert_eq!(
        options.viewports,
        vec![
            Viewport { cols: 80, rows: 24 },
            Viewport {
                cols: 100,
                rows: 30
            },
            Viewport {
                cols: 120,
                rows: 40
            },
            Viewport {
                cols: 160,
                rows: 50
            },
        ]
    );
    assert_eq!(options.out_dir, PathBuf::from("target/scenarios"));
    assert!(options.names.is_empty());
}

#[test]
fn custom_viewports_out_dir_and_names_are_parsed() {
    let flags = strings(&[
        "--viewport",
        "100x30",
        "--viewport",
        "160x50",
        "--viewport",
        "100x30",
        "--out",
        "tmp/out",
        "menu",
        "help",
    ]);
    let options = parse_options(&flags).expect("custom flags");
    assert_eq!(
        options.viewports,
        vec![
            Viewport {
                cols: 100,
                rows: 30
            },
            Viewport {
                cols: 160,
                rows: 50
            },
        ]
    );
    assert_eq!(options.out_dir, PathBuf::from("tmp/out"));
    assert_eq!(options.names, strings(&["menu", "help"]));
}

#[test]
fn invalid_viewports_and_flags_are_rejected() {
    for bad in ["0x24", "80x0", "80", "abcx24", "80x24x1"] {
        assert!(
            parse_options(&strings(&["--viewport", bad])).is_err(),
            "{bad}"
        );
    }
    assert!(parse_options(&strings(&["--viewport"])).is_err());
    assert!(parse_options(&strings(&["--out"])).is_err());
    assert!(parse_options(&strings(&["--out", ""])).is_err());
    assert!(parse_options(&strings(&["--unknown"])).is_err());
}

#[test]
fn unknown_scenario_error_lists_known_scenarios() {
    let known = strings(&["help", "menu", "settings"]);
    let err = select_scenarios(&known, &strings(&["bogus"])).expect_err("unknown scenario");
    assert!(matches!(err, ScenariosError::UnknownScenario { .. }));
    let text = err.to_string();
    assert!(text.contains("bogus"), "{text}");
    assert!(text.contains("help, menu, settings"), "{text}");
}

#[test]
fn cargo_json_extracts_oxysol_binary_and_diagnostics() {
    let lib_line = r#"{"reason":"compiler-artifact","target":{"kind":["lib"],"name":"oxysol_tui"},"executable":null}"#;
    assert!(extract_cargo_line(lib_line).is_none());

    let test_bin_line = r#"{"reason":"compiler-artifact","target":{"kind":["test"],"name":"oxysol"},"executable":"/tmp/oxysol-test"}"#;
    assert!(extract_cargo_line(test_bin_line).is_none());

    let bin_line = r#"{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"oxysol"},"executable":"/tmp/debug/oxysol"}"#;
    match extract_cargo_line(bin_line) {
        Some(CargoLine::Executable(path)) => assert_eq!(path, PathBuf::from("/tmp/debug/oxysol")),
        _ => panic!("expected oxysol executable"),
    }

    let msg_line = r#"{"reason":"compiler-message","message":{"rendered":"warning: unused\n"}}"#;
    match extract_cargo_line(msg_line) {
        Some(CargoLine::Message(text)) => assert_eq!(text, "warning: unused\n"),
        _ => panic!("expected rendered compiler message"),
    }
}

#[test]
fn manifest_summary_counts_frames_and_first_error() {
    let ok = r#"{"frames":[{"name":"a"},{"name":"b"}],"errors":[]}"#;
    let summary = parse_manifest(ok).expect("ok manifest");
    assert_eq!(summary.frames, 2);
    assert_eq!(summary.errors, 0);
    assert_eq!(summary.first_error, None);

    let failed = r#"{"frames":[{"name":"a"}],"errors":[{"line":4,"cmd":"key","message":"unknown key `Foo`"},{"line":6,"cmd":null,"message":"bad"}]}"#;
    let summary = parse_manifest(failed).expect("failed manifest");
    assert_eq!(summary.frames, 1);
    assert_eq!(summary.errors, 2);
    assert_eq!(
        summary.first_error.as_deref(),
        Some("line 4 (key): unknown key `Foo`")
    );
}

#[test]
fn readme_table_matches_every_scenario_file_and_frame() {
    let root = workspace_root().expect("workspace root");
    let known = discover_scenarios(&root).expect("scenario files");
    let readme = fs::read_to_string(root.join("dev/scenarios/README.md")).expect("read README.md");

    let mut table_rows = Vec::new();
    for line in readme.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() == 3
            && let Some(file) = cells[0].strip_prefix('`').and_then(|s| s.strip_suffix('`'))
            && let Some(stem) = file.strip_suffix(".jsonl")
        {
            table_rows.push((stem.to_owned(), cells[1].to_owned(), cells[2].to_owned()));
        }
    }

    let table_names: BTreeSet<String> = table_rows.iter().map(|(s, _, _)| s.clone()).collect();
    let file_names: BTreeSet<String> = known.iter().cloned().collect();
    assert_eq!(
        table_names, file_names,
        "README table does not match dev/scenarios/*.jsonl"
    );

    for (stem, frames_col, desc_col) in &table_rows {
        assert!(!desc_col.is_empty(), "{stem} description is empty");
        let path = root.join("dev/scenarios").join(format!("{stem}.jsonl"));
        for frame_name in snapshot_names(&path) {
            assert!(
                frames_col.contains(&format!("`{frame_name}`")),
                "{stem}: frame `{frame_name}` missing from README table cell `{frames_col}`"
            );
        }
    }
}

fn snapshot_names(path: &Path) -> Vec<String> {
    let text = fs::read_to_string(path).expect("read scenario");
    let mut names = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let val = parse(trimmed).expect("valid JSON line");
        if val.get("cmd").and_then(|v| v.as_str()) == Some("snapshot") {
            let name = val
                .get("name")
                .and_then(|v| v.as_str())
                .expect("snapshot has name");
            names.push(name.to_owned());
        }
    }
    names
}
