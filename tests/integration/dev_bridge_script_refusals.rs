//! Integration tests of `--dev-script` refusals: a folder that is not ours, the commands a script
//! refuses, the names and scales of frames, the stdin bridge's `name` refusal and the arguments.

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use super::dev_script_support::{
    SHORT, frame_files, oxysol, path_arg, read_json, read_text, run_script, stderr_of,
    write_scenario,
};

#[test]
fn a_folder_with_a_foreign_file_is_refused_and_the_file_stays() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(dir.path(), "short.jsonl", &SHORT)?;
    let out = dir.path().join("out");
    fs::create_dir_all(&out).map_err(|err| format!("create folder: {err}"))?;
    fs::write(out.join("notes.txt"), "mine").map_err(|err| format!("write notes: {err}"))?;
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr_of(&output).contains("is not empty"),
        "{}",
        stderr_of(&output)
    );
    assert_eq!(read_text(&out.join("notes.txt"))?, "mine");
    assert!(!out.join("frames").exists() && !out.join("logs.jsonl").exists());
    Ok(())
}

#[test]
fn dev_viewport_sizes_a_start_without_cols_and_rows_only() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "sizes.jsonl",
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"snapshot","name":"sized-by-viewport"}"#,
            r#"{"cmd":"start","game":"menu","cols":80,"rows":24}"#,
            r#"{"cmd":"snapshot","name":"sized-by-start"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &["--dev-viewport", "100x30"])?;
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    assert_eq!(
        manifest["viewports"],
        json!([{"cols": 100, "rows": 30}, {"cols": 80, "rows": 24}])
    );
    assert_eq!(
        (
            manifest["frames"][0]["cols"].as_u64(),
            manifest["frames"][0]["rows"].as_u64()
        ),
        (Some(100), Some(30))
    );
    assert_eq!(
        (
            manifest["frames"][1]["cols"].as_u64(),
            manifest["frames"][1]["rows"].as_u64()
        ),
        (Some(80), Some(24))
    );
    Ok(())
}

#[test]
fn a_script_refuses_its_own_output_fields_and_bad_names() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "refusals.jsonl",
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"snapshot","svg_path":"x.svg"}"#,
            r#"{"cmd":"key","key":"o","capture":{"png_path":"x.png"}}"#,
            r#"{"cmd":"snapshot","name":"Bad Name"}"#,
            r#"{"cmd":"snapshot","name":"ok-name","scale":9}"#,
            r#"{"cmd":"snapshot","name":"ok-name"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(output.status.code(), Some(1));
    let manifest = read_json(&out.join("manifest.json"))?;
    let errors = manifest["errors"]
        .as_array()
        .ok_or("errors is not a list")?;
    let lines: Vec<&Value> = errors.iter().map(|error| &error["line"]).collect();
    assert_eq!(lines, [&json!(2), &json!(3), &json!(4), &json!(5)]);
    let messages: Vec<&str> = errors
        .iter()
        .filter_map(|error| error["message"].as_str())
        .collect();
    assert!(messages[0].contains("`svg_path` is not allowed in a script"));
    assert!(messages[1].contains("`capture` is not allowed in a script"));
    assert!(messages[2].contains("must be 1 to 64 characters"));
    assert!(messages[3].contains("scale must be from 1 to 4"));
    assert_eq!(frame_files(&out)?, ["0001-ok-name.png", "0001-ok-name.svg"]);
    Ok(())
}

#[test]
fn the_stdin_bridge_refuses_a_name_and_the_script_arguments_are_checked() -> Result<(), String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_oxysol"))
        .arg("--dev-bridge")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("spawn oxysol: {err}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        writeln!(stdin, r#"{{"cmd":"start","game":"menu"}}"#)
            .map_err(|err| format!("stdin: {err}"))?;
        writeln!(stdin, r#"{{"cmd":"snapshot","name":"menu"}}"#)
            .map_err(|err| format!("stdin: {err}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|err| format!("wait: {err}"))?;
    let lines: Vec<&str> = std::str::from_utf8(&output.stdout)
        .map_err(|err| format!("utf8: {err}"))?
        .lines()
        .collect();
    let refused: Value =
        serde_json::from_str(lines[1]).map_err(|err| format!("response: {err}"))?;
    assert_eq!(refused["ok"], false);
    assert!(
        refused["error"]
            .as_str()
            .is_some_and(|text| text.contains("only for a script run"))
    );

    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(dir.path(), "short.jsonl", &SHORT)?;
    let out = dir.path().join("out");
    let without_out = oxysol(&["--dev-script".to_owned(), path_arg(&scenario)])?;
    assert_eq!(without_out.status.code(), Some(2));
    let with_bridge = run_script(&scenario, &out, &["--dev-bridge"])?;
    assert_eq!(with_bridge.status.code(), Some(2));
    assert!(
        stderr_of(&with_bridge).contains("--dev-bridge"),
        "{}",
        stderr_of(&with_bridge)
    );
    Ok(())
}

#[test]
fn a_snapshot_before_start_does_not_take_a_frame_number() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "early.jsonl",
        &[
            r#"{"cmd":"snapshot","name":"early"}"#,
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"snapshot","name":"menu"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(output.status.code(), Some(1));
    let manifest = read_json(&out.join("manifest.json"))?;
    assert_eq!(manifest["errors"][0]["line"], 1);
    assert!(
        manifest["errors"][0]["message"]
            .as_str()
            .is_some_and(|text| text.contains("no session started"))
    );
    assert_eq!(frame_files(&out)?, ["0001-menu.png", "0001-menu.svg"]);
    Ok(())
}

#[test]
fn an_error_names_the_command_unless_the_name_is_unknown_or_missing() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "names.jsonl",
        &[
            "{bad json",
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"key"}"#,
            r#"{"cmd":"nope"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    assert_eq!(run_script(&scenario, &out, &[])?.status.code(), Some(1));
    let manifest = read_json(&out.join("manifest.json"))?;
    let errors = manifest["errors"]
        .as_array()
        .ok_or("errors is not a list")?;
    assert_eq!(errors.len(), 3);
    assert_eq!(errors[0]["line"], 1);
    assert_eq!(errors[0]["cmd"], Value::Null);
    assert_eq!(errors[1]["line"], 3);
    assert_eq!(errors[1]["cmd"], "key");
    assert_eq!(errors[2]["line"], 4);
    assert_eq!(errors[2]["cmd"], Value::Null);
    Ok(())
}
