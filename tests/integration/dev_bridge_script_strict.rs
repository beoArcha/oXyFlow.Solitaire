//! Integration tests of layout warnings and `--dev-strict`: the manifest and the log record a
//! warning, the run still writes its files, and the exit code says whether the run is clean.

use serde_json::json;

use super::support::program::{
    SHORT, frame_files, oxysol, read_json, read_text, run_script, stderr_of, write_scenario,
};

#[test]
fn a_script_records_layout_warnings_in_manifest_and_log() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "moves_panel.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Tab"}"#,
            r#"{"cmd":"snapshot","name":"moves-panel-focus"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &["--dev-viewport", "200x60"])?;
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    assert_eq!(manifest["exit_reason"], "ok");
    let warnings = manifest["warnings"]
        .as_array()
        .ok_or("missing manifest warnings")?;
    assert!(
        warnings
            .iter()
            .any(|w| w["code"] == "DUAL_ACTIVE_FOCUS" && w["severity"] == "warning"),
        "expected DUAL_ACTIVE_FOCUS in manifest: {warnings:?}"
    );
    let log = read_text(&out.join("logs.jsonl"))?;
    assert!(
        log.contains("\"kind\":\"warning\""),
        "expected warning in log:\n{log}"
    );
    Ok(())
}

#[test]
fn dev_strict_exits_nonzero_on_lint_warnings_and_still_writes_outputs() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "moves_panel.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Right"}"#,
            r#"{"cmd":"key","key":"Tab"}"#,
            r#"{"cmd":"snapshot","name":"moves-panel-focus"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(
        &scenario,
        &out,
        &["--dev-viewport", "200x60", "--dev-strict"],
    )?;
    assert_eq!(
        output.status.code(),
        Some(3),
        "stderr: {}",
        stderr_of(&output)
    );
    assert!(
        stderr_of(&output).contains("layout lint issue(s) under --dev-strict"),
        "stderr: {}",
        stderr_of(&output)
    );
    assert_eq!(
        frame_files(&out)?,
        [
            "0001-moves-panel-focus.json",
            "0001-moves-panel-focus.png",
            "0001-moves-panel-focus.svg",
        ]
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    assert_eq!(manifest["exit_reason"], "lint_issues");
    let warnings = manifest["warnings"]
        .as_array()
        .ok_or("missing manifest warnings")?;
    assert!(
        warnings
            .iter()
            .any(|w| w["code"] == "DUAL_ACTIVE_FOCUS" && w["severity"] == "warning"),
        "expected DUAL_ACTIVE_FOCUS in manifest: {warnings:?}"
    );
    let log = read_text(&out.join("logs.jsonl"))?;
    assert!(
        log.contains("\"kind\":\"warning\""),
        "missing warning in log"
    );
    Ok(())
}

#[test]
fn dev_strict_exits_zero_on_clean_scenario() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(dir.path(), "short.jsonl", &SHORT)?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &["--dev-strict"])?;
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    assert_eq!(manifest["exit_reason"], "ok");
    assert_eq!(manifest["warnings"], json!([]));
    Ok(())
}

#[test]
fn dev_strict_without_dev_script_exits_two() -> Result<(), String> {
    for args in [vec!["--dev-strict"], vec!["--dev-bridge", "--dev-strict"]] {
        let owned: Vec<String> = args.into_iter().map(str::to_owned).collect();
        let output = oxysol(&owned)?;
        assert_eq!(
            output.status.code(),
            Some(2),
            "args={owned:?}, stderr: {}",
            stderr_of(&output)
        );
    }
    Ok(())
}
