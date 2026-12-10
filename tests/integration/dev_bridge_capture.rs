//! Integration tests of the `capture` fields of the dev bridge: image files after a step or a snapshot,
//! refused fields, and the dev log of a step whose write failed.

use std::path::Path;

use serde_json::{Value, json};

use super::support::program::{PNG_SIGNATURE, bridge_values, path_arg, png_size};

fn run_values(values: &[Value]) -> Result<(i32, Vec<Value>), String> {
    bridge_values(&["--dev-bridge"], values)
}

fn has_error(response: &Value, needle: &str) -> bool {
    response["error"]
        .as_str()
        .is_some_and(|text| text.contains(needle))
}

#[test]
fn capture_writes_svg_and_png_after_snapshot_and_key() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let before_svg = dir.path().join("before.svg");
    let after_svg = dir.path().join("after.svg");
    let after_png = dir.path().join("after.png");
    let (code, responses) = run_values(&[
        json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
        json!({"cmd": "snapshot", "include_text": false, "include_state": false, "svg_path": path_arg(&before_svg)}),
        json!({"cmd": "key", "key": "s", "include_state": false, "capture": {
            "svg_path": path_arg(&after_svg), "png_path": path_arg(&after_png), "scale": 2}}),
    ])?;

    assert_eq!(code, 0);
    assert!(responses.iter().all(|r| r["ok"] == true));
    assert_eq!(responses[1]["images"][0]["format"], "svg");
    assert_eq!(responses[1]["images"][0]["width"], 1080);
    assert_eq!(responses[1]["images"][0]["height"], 760);
    assert_eq!(responses[2]["frame_id"], 1);
    let written = &responses[2]["images"];
    assert_eq!(written[0]["format"], "svg");
    assert_eq!(written[1]["format"], "png");
    assert_eq!(written[1]["width"], 2160);
    assert_eq!(written[1]["height"], 1520);
    let svg_path = written[0]["path"].as_str().ok_or("missing svg path")?;
    assert!(Path::new(svg_path).is_absolute());

    let before = std::fs::read_to_string(&before_svg).map_err(|err| err.to_string())?;
    let after = std::fs::read_to_string(&after_svg).map_err(|err| err.to_string())?;
    assert!(before.contains("viewBox=\"0 0 1080 760\""));
    assert_ne!(before, after, "the key step must change the frame");
    let png = std::fs::read(&after_png).map_err(|err| err.to_string())?;
    assert_eq!(png[..8], PNG_SIGNATURE);
    assert_eq!(png_size(&png), (2160, 1520));
    Ok(())
}

#[test]
fn capture_refuses_scale_zero_and_five_before_the_step() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let png = dir.path().join("refused.png");
    let (code, responses) = run_values(&[
        json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
        json!({"cmd": "key", "key": "s", "include_state": false, "capture": {"png_path": path_arg(&png), "scale": 0}}),
        json!({"cmd": "key", "key": "s", "include_state": false, "capture": {"png_path": path_arg(&png), "scale": 5}}),
        json!({"cmd": "snapshot", "include_text": false, "include_state": false}),
    ])?;

    assert_eq!(code, 0);
    for refused in &responses[1..3] {
        assert_eq!(refused["ok"], false);
        assert_eq!(refused["frame_id"], 0);
        assert!(has_error(refused, "scale"));
    }
    assert_eq!(responses[3]["ok"], true);
    assert_eq!(responses[3]["frame_id"], 0);
    assert!(!png.exists());
    Ok(())
}

#[test]
fn capture_into_a_missing_folder_is_a_command_error_and_the_session_lives() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let missing_folder = dir.path().join("no-such-folder");
    let target = missing_folder.join("deal.svg");
    let (code, responses) = run_values(&[
        json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
        json!({"cmd": "snapshot", "include_text": false, "include_state": false, "svg_path": path_arg(&target)}),
        json!({"cmd": "snapshot", "include_text": false, "include_state": false}),
    ])?;

    assert_eq!(code, 0);
    assert_eq!(responses[1]["ok"], false);
    assert_eq!(responses[1]["frame_id"], 0);
    assert!(has_error(&responses[1], "deal.svg"));
    assert_eq!(responses[2]["ok"], true);
    assert!(responses[2].get("images").is_none());
    assert!(!missing_folder.exists());
    Ok(())
}

#[test]
fn capture_on_start_and_resize_writes_the_frame_of_that_step() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let start_png = dir.path().join("start.png");
    let resized_svg = dir.path().join("resized.svg");
    let (code, responses) = run_values(&[
        json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false,
            "capture": {"png_path": path_arg(&start_png)}}),
        json!({"cmd": "resize", "cols": 80, "rows": 24, "include_state": false,
            "capture": {"svg_path": path_arg(&resized_svg)}}),
    ])?;

    assert_eq!(code, 0);
    assert_eq!(responses[0]["frame_id"], 0);
    assert_eq!(responses[0]["images"][0]["format"], "png");
    assert_eq!(responses[0]["images"][0]["width"], 1080);
    assert_eq!(responses[1]["frame_id"], 1);
    assert_eq!(responses[1]["images"][0]["width"], 720);
    assert_eq!(responses[1]["images"][0]["height"], 456);
    let png = std::fs::read(&start_png).map_err(|err| err.to_string())?;
    assert_eq!(png_size(&png), (1080, 760));
    let svg = std::fs::read_to_string(&resized_svg).map_err(|err| err.to_string())?;
    assert!(svg.contains("viewBox=\"0 0 720 456\""));
    Ok(())
}

#[test]
fn snapshot_png_at_scale_four_has_four_times_the_grid() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let png_path = dir.path().join("scale4.png");
    let (code, responses) = run_values(&[
        json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
        json!({"cmd": "snapshot", "include_text": false, "include_state": false,
            "png_path": path_arg(&png_path), "scale": 4}),
    ])?;

    assert_eq!(code, 0);
    assert_eq!(responses[1]["images"][0]["width"], 4320);
    assert_eq!(responses[1]["images"][0]["height"], 3040);
    let png = std::fs::read(&png_path).map_err(|err| err.to_string())?;
    assert_eq!(png_size(&png), (4320, 3040));
    Ok(())
}

#[test]
fn failed_write_after_key_keeps_events_and_the_log_has_them() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let log = dir.path().join("bridge.jsonl");
    let target = dir.path().join("no-such-folder").join("deal.svg");
    let log_arg = path_arg(&log);
    let (code, responses) = bridge_values(
        &["--dev-bridge", "--dev-log", &log_arg],
        &[
            json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
            json!({"cmd": "key", "key": "s", "capture": {"svg_path": path_arg(&target)}}),
        ],
    )?;

    assert_eq!(code, 0);
    let failed = &responses[1];
    assert_eq!(failed["ok"], false);
    assert_eq!(failed["frame_id"], 1);
    assert!(has_error(failed, "deal.svg"));
    assert!(failed.get("images").is_none());
    assert_eq!(failed["state"]["game_stats"]["moves"], 1);
    let events = failed["events"].as_array().ok_or("events missing")?;
    assert!(events.iter().any(|ev| ev["kind"] == "move_applied"));

    let text = std::fs::read_to_string(&log).map_err(|err| err.to_string())?;
    let entries: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).map_err(|err| format!("{line:?}: {err}")))
        .collect::<Result<_, _>>()?;
    let has = |kind: &str, frame: u64, field: &str, value: &str| {
        entries
            .iter()
            .any(|e| e["kind"] == kind && e["frame_id"] == frame && e[field] == value)
    };
    assert!(
        entries
            .iter()
            .any(|e| e["kind"] == "transition" && e["event"] == "started" && e["frame_id"] == 0)
    );
    assert!(
        entries
            .iter()
            .any(|e| e["kind"] == "move" && e["frame_id"] == 1 && e["accepted"] == true)
    );
    assert!(has("error", 1, "source", "protocol"));
    Ok(())
}

#[test]
fn unknown_fields_are_refused_and_named_without_a_step() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let png = dir.path().join("typo.png");
    let (code, responses) = run_values(&[
        json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
        json!({"cmd": "snapshot", "include_state": false, "capture": {"png_path": path_arg(&png)}}),
        json!({"cmd": "key", "key": "s", "include_state": false, "png_path": path_arg(&png)}),
        json!({"cmd": "key", "key": "s", "include_state": false, "capture": {"pngPath": path_arg(&png)}}),
        json!({"cmd": "key", "key": "s", "include_state": false, "capture": {"png_path": path_arg(&png), "scal": 2}}),
        json!({"cmd": "snapshot", "include_state": false}),
    ])?;

    assert_eq!(code, 0);
    assert!(has_error(&responses[1], "capture"));
    assert!(has_error(&responses[2], "png_path"));
    assert!(has_error(&responses[3], "pngPath"));
    assert!(has_error(&responses[4], "scal"));
    for refused in &responses[1..5] {
        assert_eq!(refused["ok"], false);
        assert_eq!(refused["frame_id"], 0);
    }
    assert_eq!(responses[5]["frame_id"], 0);
    assert!(!png.exists());
    Ok(())
}
