//! Integration tests of layout warnings and `--dev-strict`: the manifest and the log record a
//! warning, the run still writes its files, and the exit code says whether the run is clean.

use serde_json::json;

use super::dev_bridge_warnings::warning_trigger;
use super::support::program::{
    SHORT, frame_files, oxysol, read_json, read_text, run_script, stderr_of, write_scenario,
};

#[test]
fn a_script_records_layout_warnings_in_manifest_and_log() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let mut lines = warning_trigger();
    lines.push(r#"{"cmd":"snapshot","name":"synthetic-warning"}"#);
    lines.push(r#"{"cmd":"quit"}"#);
    let scenario = write_scenario(dir.path(), "synthetic-warning.jsonl", &lines)?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &[])?;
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
            .any(|w| w["code"] == "STICKY_HOVER_AFTER_KEY" && w["severity"] == "warning"),
        "expected STICKY_HOVER_AFTER_KEY in manifest: {warnings:?}"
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
    let mut lines = warning_trigger();
    lines.push(r#"{"cmd":"snapshot","name":"synthetic-warning"}"#);
    lines.push(r#"{"cmd":"quit"}"#);
    let scenario = write_scenario(dir.path(), "synthetic-warning.jsonl", &lines)?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &["--dev-strict"])?;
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
        ["0001-synthetic-warning.png", "0001-synthetic-warning.svg"]
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    assert_eq!(manifest["exit_reason"], "lint_issues");
    let warnings = manifest["warnings"]
        .as_array()
        .ok_or("missing manifest warnings")?;
    assert!(
        warnings
            .iter()
            .any(|w| w["code"] == "STICKY_HOVER_AFTER_KEY" && w["severity"] == "warning"),
        "expected STICKY_HOVER_AFTER_KEY in manifest: {warnings:?}"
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
