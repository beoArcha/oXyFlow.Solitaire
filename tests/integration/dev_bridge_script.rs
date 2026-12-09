//! Integration tests of `--dev-script`: the batch runner through the real program. They check the
//! frames, the log, the manifest, the reuse of an output folder and the exit codes.

use serde_json::{Value, json};

use super::dev_script_support::{
    PNG_SIGNATURE, SHORT, frame_files, oxysol, path_arg, png_size, read_bytes, read_json,
    read_text, run_script, stderr_of, write_scenario,
};

#[test]
fn a_short_scenario_writes_frames_log_and_manifest() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(dir.path(), "short.jsonl", &SHORT)?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &["--seed", "12345"])?;
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    assert!(
        output.stdout.is_empty(),
        "a script writes nothing on stdout"
    );

    for stem in ["0001-menu", "0002-quick", "0003-frame-2"] {
        let svg = read_text(&out.join("frames").join(format!("{stem}.svg")))?;
        assert!(svg.starts_with("<svg"), "{stem}");
        assert!(svg.trim_end().ends_with("</svg>"), "{stem}");
        let png = read_bytes(&out.join("frames").join(format!("{stem}.png")))?;
        assert_eq!(png[..8], PNG_SIGNATURE, "{stem}");
    }

    let manifest = read_json(&out.join("manifest.json"))?;
    assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest["scenario"], path_arg(&scenario).replace('\\', "/"));
    assert_eq!(manifest["seed"], 12345);
    assert_eq!(manifest["viewports"], json!([{"cols": 120, "rows": 40}]));
    assert_eq!(manifest["elapsed_ms"], 1200);
    assert_eq!(manifest["errors"], json!([]));
    let frames = manifest["frames"]
        .as_array()
        .ok_or("frames is not a list")?;
    assert_eq!(frames.len(), 3);
    assert_eq!(frames[0]["svg"], "frames/0001-menu.svg");
    assert_eq!(frames[2]["name"], "frame-2");
    for frame in frames {
        let png_name = frame["png"].as_str().ok_or("png path")?;
        let png = read_bytes(&out.join(png_name))?;
        assert_eq!(
            png_size(&png),
            (
                frame["width"].as_u64().unwrap_or(0),
                frame["height"].as_u64().unwrap_or(0)
            )
        );
        assert_eq!(
            (frame["width"].as_u64(), frame["height"].as_u64()),
            (Some(1080), Some(760))
        );
        assert_eq!(
            (frame["cols"].as_u64(), frame["rows"].as_u64()),
            (Some(120), Some(40))
        );
    }

    let log = read_text(&out.join("logs.jsonl"))?;
    let kinds: Vec<Value> = log
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).map(|entry| entry["kind"].clone()))
        .collect::<Result<_, _>>()
        .map_err(|err| format!("log line: {err}"))?;
    assert!(kinds.contains(&json!("command")) && kinds.contains(&json!("transition")));
    Ok(())
}

#[test]
fn two_runs_give_identical_files_and_a_reused_folder_keeps_no_old_frame() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(dir.path(), "short.jsonl", &SHORT)?;
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    assert_eq!(run_script(&scenario, &first, &[])?.status.code(), Some(0));
    assert_eq!(run_script(&scenario, &second, &[])?.status.code(), Some(0));
    for name in ["0001-menu.svg", "0002-quick.svg", "0003-frame-2.svg"] {
        let a = read_bytes(&first.join("frames").join(name))?;
        let b = read_bytes(&second.join("frames").join(name))?;
        assert_eq!(a, b, "{name}");
    }
    for name in ["logs.jsonl", "manifest.json"] {
        assert_eq!(
            read_bytes(&first.join(name))?,
            read_bytes(&second.join(name))?,
            "{name}"
        );
    }

    let longer = write_scenario(dir.path(), "longer.jsonl", &SHORT)?;
    let shorter = write_scenario(
        dir.path(),
        "one.jsonl",
        &[SHORT[0], SHORT[1], r#"{"cmd":"quit"}"#],
    )?;
    let reused = dir.path().join("reused");
    assert_eq!(run_script(&longer, &reused, &[])?.status.code(), Some(0));
    let output = run_script(&shorter, &reused, &[])?;
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    assert_eq!(frame_files(&reused)?, ["0001-menu.png", "0001-menu.svg"]);
    let fresh = dir.path().join("fresh");
    assert_eq!(run_script(&shorter, &fresh, &[])?.status.code(), Some(0));
    assert_eq!(
        read_bytes(&reused.join("logs.jsonl"))?,
        read_bytes(&fresh.join("logs.jsonl"))?
    );
    let manifest = read_json(&reused.join("manifest.json"))?;
    assert_eq!(manifest["frames"].as_array().map(Vec::len), Some(1));
    Ok(())
}

#[test]
fn a_failing_command_is_recorded_and_the_run_goes_on() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "failing.jsonl",
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"snapshot","name":"before"}"#,
            "",
            r#"{"cmd":"key","key":"Foo"}"#,
            r#"{"cmd":"snapshot","name":"after"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr_of(&output).contains("1 command(s) failed"),
        "{}",
        stderr_of(&output)
    );
    assert_eq!(
        frame_files(&out)?.len(),
        4,
        "two frames, each as SVG and PNG"
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    assert_eq!(manifest["errors"][0]["line"], 4);
    assert_eq!(manifest["errors"][0]["cmd"], "key");
    assert!(
        manifest["errors"][0]["message"]
            .as_str()
            .is_some_and(|text| text.contains("unknown key `Foo`"))
    );
    assert_eq!(manifest["frames"][1]["name"], "after");
    Ok(())
}

#[test]
fn the_manifest_seed_is_the_first_known_seed() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "seed.jsonl",
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"start","game":"klondike","seed":5}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    assert_eq!(run_script(&scenario, &out, &[])?.status.code(), Some(0));
    assert_eq!(read_json(&out.join("manifest.json"))?["seed"], 5);
    Ok(())
}

#[test]
fn a_resize_adds_its_size_to_the_viewports() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "resize.jsonl",
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"resize","cols":80,"rows":24}"#,
            r#"{"cmd":"snapshot","name":"small"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    assert_eq!(
        manifest["viewports"],
        json!([{"cols": 120, "rows": 40}, {"cols": 80, "rows": 24}])
    );
    assert_eq!(manifest["frames"][0]["cols"], 80);
    assert_eq!(manifest["frames"][0]["rows"], 24);
    Ok(())
}

#[test]
fn a_script_records_layout_warnings_in_manifest_and_log() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "dock_board.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"key","key":"?"}"#,
            r#"{"cmd":"key","key":"d"}"#,
            r#"{"cmd":"key","key":"F6"}"#,
            r#"{"cmd":"snapshot","name":"docked-focus"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &["--dev-viewport", "160x50"])?;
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
        "dock_board.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"key","key":"?"}"#,
            r#"{"cmd":"key","key":"d"}"#,
            r#"{"cmd":"key","key":"F6"}"#,
            r#"{"cmd":"snapshot","name":"docked-focus"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(
        &scenario,
        &out,
        &["--dev-viewport", "160x50", "--dev-strict"],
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
        ["0001-docked-focus.png", "0001-docked-focus.svg"]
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
