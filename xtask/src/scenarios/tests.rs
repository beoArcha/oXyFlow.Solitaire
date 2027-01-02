use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

use super::runner::{RunRow, summarize_output};
use super::summary::{CargoLine, extract_cargo_line, parse_manifest};
use super::{
    ScenariosError, Viewport, discover_scenarios, opens_entries, parse_options, select_scenarios,
};
use crate::check::workspace_root;
use crate::error::XtaskError;
use crate::test_support::TempDir;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn default_options_cover_four_viewports_and_target_scenarios() {
    let options = parse_options(&[]).expect("default flags");
    assert_eq!(
        options.viewports_for("menu"),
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
    assert!(!options.strict);
}

#[test]
fn default_options_add_the_wide_viewport_only_to_klondike_and_spider() {
    let options = parse_options(&[]).expect("default flags");
    let wide = Viewport {
        cols: 200,
        rows: 60,
    };

    assert!(options.viewports_for("klondike").contains(&wide));
    assert!(options.viewports_for("spider").contains(&wide));
    for name in ["pyramid", "yukon", "menu", "help", "settings"] {
        assert!(!options.viewports_for(name).contains(&wide), "{name}");
    }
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
        "--strict",
        "menu",
        "help",
    ]);
    let options = parse_options(&flags).expect("custom flags");
    assert_eq!(
        options.viewports_for("menu"),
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
    assert_eq!(
        options.viewports_for("klondike"),
        options.viewports_for("menu")
    );
    assert_eq!(options.out_dir, PathBuf::from("tmp/out"));
    assert_eq!(options.names, strings(&["menu", "help"]));
    assert!(options.strict);
}

#[test]
fn invalid_viewport_values_are_rejected_with_the_value_they_came_from() {
    let cases = ["0x24", "80x0", "80", "abcx24", "80x24x1"];

    for bad in cases {
        let result = parse_options(&strings(&["--viewport", bad]));

        assert!(
            matches!(&result, Err(XtaskError::Scenarios(ScenariosError::InvalidViewport { value })) if value == bad),
            "{bad}: {result:?}"
        );
    }
}

#[test]
fn missing_flag_values_and_unknown_flags_are_usage_errors() {
    let cases = [
        strings(&["--viewport"]),
        strings(&["--out"]),
        strings(&["--out", ""]),
        strings(&["--unknown"]),
    ];

    for flags in cases {
        let result = parse_options(&flags);

        assert!(
            matches!(&result, Err(XtaskError::Usage(_))),
            "{flags:?}: {result:?}"
        );
    }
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
fn a_library_artifact_line_extracts_to_nothing() {
    let lib_line = r#"{"reason":"compiler-artifact","target":{"kind":["lib"],"name":"oxysol_tui"},"executable":null}"#;

    let extracted = extract_cargo_line(lib_line);

    assert!(extracted.is_none());
}

#[test]
fn a_test_artifact_line_extracts_to_nothing() {
    let test_bin_line = r#"{"reason":"compiler-artifact","target":{"kind":["test"],"name":"oxysol"},"executable":"/tmp/oxysol-test"}"#;

    let extracted = extract_cargo_line(test_bin_line);

    assert!(extracted.is_none());
}

#[test]
fn cargo_json_extracts_the_oxysol_executable() {
    let bin_line = r#"{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"oxysol"},"executable":"/tmp/debug/oxysol"}"#;

    let extracted = extract_cargo_line(bin_line);

    match extracted {
        Some(CargoLine::Executable(path)) => assert_eq!(path, PathBuf::from("/tmp/debug/oxysol")),
        _ => panic!("expected oxysol executable"),
    }
}

#[test]
fn cargo_json_extracts_a_compiler_message() {
    let msg_line = r#"{"reason":"compiler-message","message":{"rendered":"warning: unused\n"}}"#;

    let extracted = extract_cargo_line(msg_line);

    match extracted {
        Some(CargoLine::Message(text)) => assert_eq!(text, "warning: unused\n"),
        _ => panic!("expected rendered compiler message"),
    }
}

#[test]
fn an_ok_manifest_counts_frames_and_has_no_first_error() {
    let ok = r#"{"frames":[{"name":"a"},{"name":"b"}],"errors":[]}"#;

    let summary = parse_manifest(ok).expect("ok manifest");

    assert_eq!(summary.frames, 2);
    assert_eq!(summary.errors, 0);
    assert_eq!(summary.first_error, None);
}

#[test]
fn a_failed_manifest_counts_errors_and_names_only_the_first() {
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
fn broken_manifest_missing_frames_or_errors_is_an_error() {
    for (bad, expected) in [
        (r#"{}"#, "missing field `frames`"),
        (r#"{"frames":[]}"#, "missing field `errors`"),
        (r#"{"errors":[]}"#, "missing field `frames`"),
        (
            r#"{"frames":"not-an-array","errors":[]}"#,
            "invalid type: string \"not-an-array\", expected a sequence",
        ),
        (
            r#"{"frames":[],"errors":[{"cmd":"key","message":"missing line"}]}"#,
            "missing field `line`",
        ),
    ] {
        let err = parse_manifest(bad).expect_err(bad);
        assert!(err.to_string().contains(expected), "{bad}: {err}");
    }
}

fn failed_row(viewport: Viewport, first_error: &str) -> RunRow {
    RunRow {
        scenario: "menu".to_owned(),
        viewport,
        frames: 0,
        errors: 1,
        first_error: Some(first_error.to_owned()),
    }
}

#[test]
fn a_failed_process_without_a_manifest_uses_its_stderr_as_the_first_error() {
    let temp = TempDir::new("scenarios-no-manifest");
    let dir = temp.path();
    let vp = Viewport {
        cols: 100,
        rows: 30,
    };
    let failing = failed_output("output folder refused");

    let row = summarize_output(dir, "menu", vp, &failing).expect("missing manifest");

    assert_eq!(row, failed_row(vp, "output folder refused"));
}

#[test]
fn a_failed_process_ignores_a_stale_manifest_and_uses_its_stderr() {
    let temp = TempDir::new("scenarios-stale-manifest");
    let dir = temp.path();
    let vp = Viewport {
        cols: 100,
        rows: 30,
    };
    fs::write(
        dir.join("manifest.json"),
        r#"{"frames":[{"name":"old-a"},{"name":"old-b"}],"errors":[]}"#,
    )
    .expect("write stale manifest");
    let failing = failed_output("output folder refused");

    let row = summarize_output(dir, "menu", vp, &failing).expect("stale manifest");

    assert_eq!(row, failed_row(vp, "output folder refused"));
}

#[test]
fn a_failed_process_with_empty_stderr_reports_its_exit_status() {
    let temp = TempDir::new("scenarios-quiet-fail");
    let dir = temp.path();
    let vp = Viewport {
        cols: 100,
        rows: 30,
    };
    fs::write(
        dir.join("manifest.json"),
        r#"{"frames":[{"name":"old-a"},{"name":"old-b"}],"errors":[]}"#,
    )
    .expect("write stale manifest");
    let quiet_fail = failed_output("");

    let row = summarize_output(dir, "menu", vp, &quiet_fail).expect("quiet fail");

    assert_eq!(row.frames, 0);
    assert_eq!(row.errors, 1);
    assert!(
        row.first_error
            .as_deref()
            .is_some_and(|msg| msg.contains("process exited with")),
        "{:?}",
        row.first_error
    );
}

fn failed_output(stderr: &str) -> Output {
    #[cfg(windows)]
    let status = Command::new("cmd")
        .args(["/c", "exit 2"])
        .status()
        .expect("exit status");
    #[cfg(not(windows))]
    let status = Command::new("sh")
        .args(["-c", "exit 2"])
        .status()
        .expect("exit status");
    Output {
        status,
        stdout: Vec::new(),
        stderr: stderr.as_bytes().to_vec(),
    }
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
        let val: Value = serde_json::from_str(trimmed).expect("valid JSON line");
        if val.get("cmd").and_then(Value::as_str) == Some("snapshot") {
            let name = val
                .get("name")
                .and_then(Value::as_str)
                .expect("snapshot has name");
            names.push(name.to_owned());
        }
    }
    names
}

#[test]
fn a_viewport_below_the_minimum_grid_is_not_supported() {
    assert!(!Viewport { cols: 80, rows: 24 }.is_supported());
    assert!(
        !Viewport {
            cols: 100,
            rows: 29
        }
        .is_supported()
    );
    assert!(!Viewport { cols: 99, rows: 30 }.is_supported());
    assert!(
        Viewport {
            cols: 100,
            rows: 30
        }
        .is_supported()
    );
    assert!(
        Viewport {
            cols: 160,
            rows: 50
        }
        .is_supported()
    );
}

#[test]
fn only_a_scenario_that_opens_entries_by_id_needs_the_minimum_grid() {
    let root = workspace_root().expect("the workspace root");
    assert!(opens_entries(&root, "settings").expect("the settings scenario"));
    assert!(opens_entries(&root, "wins").expect("the wins scenario"));
    assert!(!opens_entries(&root, "help").expect("the help scenario"));
}
