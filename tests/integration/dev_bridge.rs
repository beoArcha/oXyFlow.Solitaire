use serde_json::{Value, json};

use super::dev_bridge_warnings::warning_trigger;
use super::support::program::{
    bridge, bridge_responses, bridge_values, frame_files, path_arg, read_bytes, read_json,
    run_script, run_with_input, stderr_of, write_scenario,
};

fn find_cell(text_frame: &str, needle: &str) -> Option<(u16, u16)> {
    text_frame.lines().enumerate().find_map(|(row, line)| {
        let byte = line.find(needle)?;
        let col = line[..byte].chars().count();
        Some((u16::try_from(col).ok()?, u16::try_from(row).ok()?))
    })
}

fn has_event(response: &Value, kind: &str) -> bool {
    response["events"]
        .as_array()
        .is_some_and(|events| events.iter().any(|ev| ev["kind"] == kind))
}

#[test]
fn dev_bridge_drives_menus_seeded_klondike_keyboard_mouse_resize_and_quit() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","cols":120,"rows":40,"game":"menu","ascii":false,"colors":"truecolor","lang":"en-US","theme":"dark"}"#,
            r#"{"cmd":"key","key":"?"}"#,
            r#"{"cmd":"key","key":"Esc"}"#,
            r#"{"cmd":"action","id":"settings"}"#,
            r#"{"cmd":"key","key":"Esc"}"#,
            r#"{"cmd":"action","id":"new_game"}"#,
            r#"{"cmd":"key","key":"Esc"}"#,
            r#"{"cmd":"start","cols":120,"rows":40,"game":"klondike","seed":12345,"include_text":true}"#,
            r#"{"cmd":"key","key":"s"}"#,
            r#"{"cmd":"key","key":"a"}"#,
            r#"{"cmd":"resize","cols":80,"rows":24,"include_text":true}"#,
            r#"{"cmd":"tick","ms":1000}"#,
            r#"{"cmd":"snapshot","include_text":true,"include_state":true}"#,
            r#"{"cmd":"resize","cols":120,"rows":40}"#,
            r#"{"cmd":"tick","ms":1000}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;

    assert_eq!(code, 0);
    assert_eq!(responses.len(), 16);
    assert!(responses.iter().all(|r| r["ok"] == true));
    assert_eq!(responses[0]["frame_id"], 0);
    assert_eq!(responses[0]["state"]["screen"], "main_menu");
    assert_eq!(responses[1]["state"]["active_overlay"], "help");
    assert_eq!(responses[2]["state"]["active_overlay"], Value::Null);
    assert_eq!(responses[3]["state"]["screen"], "settings");
    assert_eq!(responses[5]["state"]["screen"], "game_select");

    let klondike = &responses[7];
    assert_eq!(klondike["frame_id"], 0);
    assert_eq!(klondike["state"]["screen"], "board");
    assert_eq!(klondike["state"]["game_stats"]["seed"], 12345);
    assert_eq!(klondike["state"]["game_stats"]["moves"], 0);
    let board_text = klondike["text_frame"]
        .as_str()
        .ok_or_else(|| "missing klondike text_frame".to_owned())?;

    let after_stock = &responses[8];
    assert_eq!(after_stock["state"]["game_stats"]["moves"], 1);
    assert!(has_event(after_stock, "move_applied"));

    let after_resize = &responses[10];
    let resized_text = after_resize["text_frame"]
        .as_str()
        .ok_or_else(|| "missing resized text_frame".to_owned())?;
    assert!(resized_text.contains("Terminal too small"));
    assert!(has_event(after_resize, "resized"));

    assert_eq!(responses[11]["state"]["game_stats"]["elapsed_ms"], 0);
    assert!(responses[12]["text_frame"].is_string());
    assert!(responses[12]["state"].is_object());
    assert_eq!(responses[14]["state"]["game_stats"]["elapsed_ms"], 1000);
    assert!(has_event(&responses[15], "quit"));

    let (x, y) = find_cell(board_text, "x24")
        .map(|(col, row)| (col, row.saturating_sub(1)))
        .ok_or_else(|| format!("stock counter not found in board:\n{board_text}"))?;
    let mouse_cmd =
        format!(r#"{{"cmd":"mouse","action":"click","x":{x},"y":{y},"include_state":true}}"#);
    let (mouse_code, mouse_responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","cols":120,"rows":40,"game":"klondike","seed":12345}"#,
            &mouse_cmd,
            r#"{"cmd":"mouse","action":"move","x":10,"y":5}"#,
            r#"{"cmd":"mouse","action":"double_click","x":10,"y":10}"#,
            r#"{"cmd":"mouse","action":"right_click","x":10,"y":10}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(mouse_code, 0);
    assert_eq!(mouse_responses.len(), 6);
    assert!(mouse_responses.iter().all(|r| r["ok"] == true));
    assert_eq!(mouse_responses[1]["state"]["game_stats"]["moves"], 1);
    assert_eq!(mouse_responses[2]["state"]["hover"]["x"], 10);
    assert_eq!(mouse_responses[2]["state"]["hover"]["y"], 5);
    Ok(())
}

#[test]
fn dev_bridge_handles_malformed_json_unknown_commands_and_illegal_move_events() -> Result<(), String>
{
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            "{bad json",
            r#"{"cmd":"unknown_cmd"}"#,
            r#"{"cmd":"key","key":"Enter"}"#,
            r#"{"cmd":"start","cols":120,"rows":40,"game":"klondike","seed":12345}"#,
            r#"{"cmd":"key","key":"u"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses.len(), 6);
    assert_eq!(responses[0]["ok"], false);
    assert_eq!(responses[1]["ok"], false);
    assert_eq!(responses[2]["ok"], false);
    assert_eq!(responses[3]["ok"], true);
    assert_eq!(responses[4]["ok"], true);
    assert!(responses[4]["state"]["last_error"].is_string());
    assert!(has_event(&responses[4], "move_rejected"));
    assert_eq!(responses[5]["ok"], true);
    Ok(())
}

#[test]
fn dev_bridge_is_byte_identical_across_runs_with_same_seed_and_script() -> Result<(), String> {
    let script = [
        r#"{"cmd":"start","cols":120,"rows":40,"game":"klondike","include_text":true,"include_state":true}"#,
        r#"{"cmd":"key","key":"s","include_text":true}"#,
        r#"{"cmd":"key","key":"Right","include_text":true}"#,
        r#"{"cmd":"key","key":"u","include_text":true}"#,
        r#"{"cmd":"tick","ms":500,"include_text":true}"#,
        r#"{"cmd":"resize","cols":100,"rows":30,"include_text":true}"#,
        r#"{"cmd":"snapshot","include_text":true,"include_state":true}"#,
        r#"{"cmd":"quit"}"#,
    ];
    let args = ["--dev-bridge", "--seed", "4242"];
    let (code1, raw1, resp1) = bridge(&args, &script)?;
    let (code2, raw2, resp2) = bridge(&args, &script)?;

    assert_eq!(code1, 0);
    assert_eq!(code2, 0);
    assert_eq!(raw1, raw2, "bridge stdout must be byte-identical");
    assert_eq!(resp1.len(), script.len());
    assert_eq!(resp1[0]["state"]["game_stats"]["seed"], 4242);
    for (first, second) in resp1.iter().zip(resp2.iter()) {
        assert_eq!(first["frame_id"], second["frame_id"]);
        assert_eq!(first["text_frame"], second["text_frame"]);
        assert_eq!(first["state"], second["state"]);
    }
    Ok(())
}

#[test]
fn dev_log_records_all_events_and_fails_cleanly_on_unwritable_path() -> Result<(), String> {
    let temp = tempfile::tempdir().map_err(|err| format!("tempdir: {err}"))?;
    let log_path = temp.path().join("trace.jsonl");
    let log_arg = log_path.to_string_lossy().into_owned();
    let script = [
        r#"{"cmd":"start","cols":120,"rows":40,"game":"klondike"}"#,
        r#"{"cmd":"key","key":"u"}"#,
        r#"{"cmd":"key","key":"?"}"#,
        r#"{"cmd":"key","key":"Esc"}"#,
        r#"{"cmd":"key","key":"s"}"#,
        r#"{"cmd":"key","key":"Right"}"#,
        r#"{"cmd":"bogus"}"#,
        r#"{"cmd":"quit"}"#,
    ];
    let args = ["--dev-bridge", "--seed", "99", "--dev-log", &log_arg];
    let (code, _, _) = bridge(&args, &script)?;
    assert_eq!(code, 0);

    let text = std::fs::read_to_string(&log_path).map_err(|err| format!("read log: {err}"))?;
    let entries: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).map_err(|err| format!("parse log line: {err}")))
        .collect::<Result<Vec<_>, _>>()?;
    for kind in ["command", "transition", "focus", "move", "error"] {
        assert!(
            entries.iter().any(|entry| entry["kind"] == kind),
            "missing `{kind}` entry in log:\n{text}"
        );
    }
    assert!(entries.iter().all(|entry| entry.get("frame_id").is_some()));
    assert!(
        entries
            .iter()
            .filter(|entry| entry["kind"] == "error")
            .all(|entry| entry["source"] == "protocol"),
        "only protocol failures are errors:\n{text}"
    );
    assert!(
        !entries
            .iter()
            .any(|entry| entry["kind"] == "error" && entry["message"] == "Nothing to undo."),
        "a refused move is a player notice, not an error:\n{text}"
    );

    let bad_log = temp.path().join("no_such_dir").join("trace.jsonl");
    let bad_arg = bad_log.to_string_lossy().into_owned();
    let bad_out = run_with_input(&["--dev-bridge", "--dev-log", &bad_arg], &[])?;
    assert_eq!(bad_out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&bad_out.stderr);
    assert!(stderr.contains("cannot open dev log"), "stderr: {stderr}");

    let log_only = run_with_input(&["--dev-log", &log_arg], &[])?;
    assert_eq!(log_only.status.code(), Some(2));
    Ok(())
}

#[test]
fn layout_warnings_appear_in_bridge_responses_and_dev_log() -> Result<(), String> {
    let temp = tempfile::tempdir().map_err(|err| format!("tempdir: {err}"))?;
    let log_path = temp.path().join("warn.jsonl");
    let log_arg = log_path.to_string_lossy().into_owned();
    let mut script = warning_trigger();
    script.push(r#"{"cmd":"snapshot","include_state":false,"include_text":false}"#);
    script.push(r#"{"cmd":"quit"}"#);
    let (code, _, responses) = bridge(&["--dev-bridge", "--dev-log", &log_arg], &script)?;
    assert_eq!(code, 0);
    for resp in &responses {
        assert!(
            resp.get("warnings").and_then(Value::as_array).is_some(),
            "missing warnings array in {resp}"
        );
    }
    let down_warnings = responses[1]["warnings"]
        .as_array()
        .ok_or("missing warnings on the synthetic trace")?;
    for frame_id in [1, 2] {
        assert!(
            down_warnings
                .iter()
                .any(|w| w["code"] == "STICKY_HOVER_AFTER_KEY"
                    && w["severity"] == "warning"
                    && w["frame_id"] == frame_id),
            "expected STICKY_HOVER_AFTER_KEY warning at frame {frame_id}: {down_warnings:?}"
        );
    }

    let log_text = std::fs::read_to_string(&log_path).map_err(|err| format!("read log: {err}"))?;
    let entries: Vec<Value> = log_text
        .lines()
        .map(|line| serde_json::from_str(line).map_err(|err| format!("parse log line: {err}")))
        .collect::<Result<Vec<_>, _>>()?;
    let log_warnings: Vec<&Value> = entries
        .iter()
        .filter(|entry| entry["kind"] == "warning")
        .collect();
    assert_eq!(
        log_warnings.len(),
        2,
        "expected 2 logged warnings, got {log_warnings:?}"
    );
    assert_eq!(log_warnings[0]["code"], "STICKY_HOVER_AFTER_KEY");
    assert_eq!(log_warnings[0]["severity"], "warning");
    assert_eq!(log_warnings[0]["frame_id"], 1);
    assert!(log_warnings[0]["rect"].is_object());
    assert_eq!(log_warnings[1]["code"], "STICKY_HOVER_AFTER_KEY");
    assert_eq!(log_warnings[1]["severity"], "warning");
    assert_eq!(log_warnings[1]["frame_id"], 2);
    assert!(log_warnings[1]["rect"].is_object());
    Ok(())
}

#[test]
fn snapshot_writes_the_game_export_beside_the_pictures_of_the_same_frame() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let svg_path = dir.path().join("frame.svg");
    let png_path = dir.path().join("frame.png");
    let json_path = dir.path().join("frame.json");
    let player_path = dir.path().join("player.json");
    let (code, responses) = bridge_values(
        &["--dev-bridge"],
        &[
            json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
            json!({"cmd": "tick", "ms": 2000, "include_state": false}),
            json!({"cmd": "snapshot", "include_state": false, "include_text": false,
                "svg_path": path_arg(&svg_path), "png_path": path_arg(&png_path),
                "json_path": path_arg(&json_path)}),
            json!({"cmd": "snapshot", "include_state": false, "include_text": false,
                "json_path": path_arg(&player_path), "view": "player"}),
        ],
    )?;
    assert_eq!(code, 0);
    assert!(responses.iter().all(|r| r["ok"] == true), "{responses:?}");
    let snap = &responses[2];
    assert_eq!(snap["frame_id"], responses[1]["frame_id"]);
    let reported = snap["json"].as_str().unwrap_or_default().replace('\\', "/");
    assert_eq!(reported, path_arg(&json_path).replace('\\', "/"));
    let images = snap["images"].as_array().ok_or("images missing")?;
    let formats: Vec<&str> = images
        .iter()
        .map(|image| image["format"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(
        formats,
        ["svg", "png"],
        "the export is not an image: {images:?}"
    );

    let export = read_json(&json_path)?;
    assert_eq!(
        export["view"], "full",
        "the developer default view: {export}"
    );
    assert_eq!(export["seed"], "12345");
    assert_eq!(export["counters"]["elapsed_seconds"], 2);
    assert_eq!(export["counters"]["moves"], 0);
    assert_eq!(export["moves"], json!([]));
    assert!(
        export["piles"]
            .as_array()
            .is_some_and(|piles| !piles.is_empty())
    );

    assert_eq!(responses[3]["frame_id"], snap["frame_id"]);
    let player = read_json(&player_path)?;
    assert_eq!(player["view"], "player");
    assert!(
        player.get("seed").is_none(),
        "no seed in the player view: {player}"
    );
    assert!(
        player.get("moves").is_none(),
        "no moves in the player view: {player}"
    );
    Ok(())
}

#[test]
fn snapshot_json_path_without_a_game_is_an_error_and_writes_no_picture() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let svg_path = dir.path().join("menu.svg");
    let json_path = dir.path().join("menu.json");
    let (code, responses) = bridge_values(
        &["--dev-bridge"],
        &[
            json!({"cmd": "start", "game": "menu", "include_state": false}),
            json!({"cmd": "snapshot", "include_state": false, "include_text": false,
                "svg_path": path_arg(&svg_path), "json_path": path_arg(&json_path)}),
            json!({"cmd": "snapshot", "include_state": false, "include_text": false}),
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[1]["ok"], false);
    assert_eq!(responses[1]["frame_id"], 0);
    let error = responses[1]["error"].as_str().unwrap_or_default();
    assert!(
        error.contains("no game is running to export"),
        "error: {error}"
    );
    assert!(!svg_path.exists(), "no picture is written without a game");
    assert!(!json_path.exists());
    assert_eq!(
        responses[2]["ok"], true,
        "the session stays alive: {responses:?}"
    );
    Ok(())
}

#[test]
fn snapshot_outputs_that_share_a_file_are_refused_and_nothing_is_written() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let shared = dir.path().join("deal.out");
    let path = path_arg(&shared);
    let (code, responses) = bridge_values(
        &["--dev-bridge"],
        &[
            json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
            json!({"cmd": "snapshot", "svg_path": path, "json_path": path}),
            json!({"cmd": "snapshot", "png_path": path, "json_path": path}),
            json!({"cmd": "snapshot", "svg_path": path, "png_path": path}),
        ],
    )?;
    assert_eq!(code, 0);
    for response in &responses[1..4] {
        assert_eq!(response["ok"], false);
        let error = response["error"].as_str().unwrap_or_default();
        assert!(
            error.contains("two outputs name the same file"),
            "error names the cause: {error}"
        );
    }
    assert!(!shared.exists(), "a refused snapshot writes no file");
    Ok(())
}

#[test]
fn snapshot_json_path_into_a_missing_folder_is_ok_false_and_the_pictures_stay() -> Result<(), String>
{
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let svg_path = dir.path().join("deal.svg");
    let missing = dir.path().join("no-such-folder");
    let json_path = missing.join("deal.json");
    let (code, responses) = bridge_values(
        &["--dev-bridge"],
        &[
            json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
            json!({"cmd": "snapshot", "include_state": false, "include_text": false,
                "svg_path": path_arg(&svg_path), "json_path": path_arg(&json_path)}),
            json!({"cmd": "snapshot", "include_state": false, "include_text": false}),
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[1]["ok"], false);
    assert_eq!(responses[1]["frame_id"], 0);
    let error = responses[1]["error"].as_str().unwrap_or_default();
    assert!(error.contains("deal.json"), "error names the path: {error}");
    assert!(
        error.contains("does not exist"),
        "error names the cause: {error}"
    );
    assert!(
        responses[1].get("json").is_none(),
        "no json reported: {responses:?}"
    );
    assert!(
        responses[1].get("images").is_none(),
        "images omitted as for pictures: {responses:?}"
    );
    assert!(
        svg_path.exists(),
        "the picture written before the export stays"
    );
    assert!(!missing.exists(), "the folder is never created");
    assert_eq!(
        responses[2]["ok"], true,
        "the session stays alive: {responses:?}"
    );
    Ok(())
}

#[test]
fn a_script_writes_the_export_beside_each_game_picture_and_lists_it_in_the_manifest()
-> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "export.jsonl",
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"snapshot","name":"menu"}"#,
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"tick","ms":2000}"#,
            r#"{"cmd":"snapshot","name":"board"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    for out in [&first, &second] {
        let output = run_script(&scenario, out, &[])?;
        assert_eq!(
            output.status.code(),
            Some(0),
            "stderr: {}",
            stderr_of(&output)
        );
    }
    assert_eq!(
        frame_files(&first)?,
        [
            "0001-menu.png",
            "0001-menu.svg",
            "0002-board.json",
            "0002-board.png",
            "0002-board.svg"
        ]
    );
    let manifest = read_json(&first.join("manifest.json"))?;
    assert_eq!(manifest["errors"], json!([]));
    let frames = manifest["frames"]
        .as_array()
        .ok_or("frames is not a list")?;
    assert!(
        frames[0].get("json").is_none(),
        "menu frame has no export: {frames:?}"
    );
    assert_eq!(frames[1]["json"], "frames/0002-board.json");
    assert_eq!(frames[1]["frame_id"], 1);
    let export = read_json(&first.join("frames").join("0002-board.json"))?;
    assert_eq!(
        export["view"], "full",
        "the developer default view: {export}"
    );
    assert_eq!(export["counters"]["elapsed_seconds"], 2);

    for name in [
        "0002-board.json",
        "0002-board.svg",
        "logs.jsonl",
        "manifest.json",
    ] {
        let a = if name.starts_with("0002") {
            read_bytes(&first.join("frames").join(name))?
        } else {
            read_bytes(&first.join(name))?
        };
        let b = if name.starts_with("0002") {
            read_bytes(&second.join("frames").join(name))?
        } else {
            read_bytes(&second.join(name))?
        };
        assert_eq!(a, b, "{name} identical across runs");
    }

    let rerun = run_script(&scenario, &first, &[])?;
    assert_eq!(
        rerun.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&rerun)
    );
    assert_eq!(
        frame_files(&first)?.len(),
        5,
        "a rerun clears the earlier json frames"
    );
    Ok(())
}

#[test]
fn a_script_refuses_json_path_but_accepts_the_view() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "refusals.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":7}"#,
            r#"{"cmd":"snapshot","name":"own","json_path":"x.json"}"#,
            r#"{"cmd":"snapshot","name":"board","view":"player"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(
        output.status.code(),
        Some(1),
        "stderr: {}",
        stderr_of(&output)
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    let errors = manifest["errors"]
        .as_array()
        .ok_or("errors is not a list")?;
    assert_eq!(errors.len(), 1, "one refusal: {manifest}");
    let message = errors[0]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("`json_path` is not allowed in a script"),
        "message: {message}"
    );
    assert_eq!(
        frame_files(&out)?,
        ["0001-board.json", "0001-board.png", "0001-board.svg"]
    );
    let export = read_json(&out.join("frames").join("0001-board.json"))?;
    assert_eq!(export["view"], "player", "the view is accepted: {export}");
    Ok(())
}

#[test]
fn export_command_refuses_a_wrong_view_without_advancing_the_frame() -> Result<(), String> {
    let (code, responses) = bridge_values(
        &["--dev-bridge"],
        &[
            json!({"cmd": "start", "game": "klondike", "seed": 12345, "include_state": false}),
            json!({"cmd": "export", "view": "bogus"}),
            json!({"cmd": "export", "format": "yaml"}),
            json!({"cmd": "export"}),
            json!({"cmd": "snapshot", "include_state": false, "include_text": false}),
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[1]["ok"], false);
    let view_error = responses[1]["error"].as_str().unwrap_or_default();
    assert!(view_error.contains("player"), "error: {view_error}");
    assert_eq!(responses[2]["ok"], false);
    for refused in &responses[1..3] {
        assert_eq!(refused["frame_id"], 0, "no frame advanced: {refused}");
        assert!(refused.get("export").is_none(), "{refused}");
    }
    assert_eq!(responses[3]["ok"], true, "{responses:?}");
    assert_eq!(responses[3]["frame_id"], 0, "export advances no frame");
    let text = responses[3]["export"]
        .as_str()
        .ok_or("export text missing")?;
    let value: Value = serde_json::from_str(text).map_err(|err| format!("parse: {err}"))?;
    assert_eq!(
        value["view"], "player",
        "the player view is the default: {text}"
    );
    assert!(responses[3]["state"].is_object());
    assert_eq!(responses[4]["frame_id"], 0);
    Ok(())
}

#[test]
fn a_script_refuses_export_and_says_snapshot_writes_it() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "export-refusal.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":7}"#,
            r#"{"cmd":"export"}"#,
            r#"{"cmd":"snapshot","name":"board"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(
        output.status.code(),
        Some(1),
        "stderr: {}",
        stderr_of(&output)
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    let errors = manifest["errors"]
        .as_array()
        .ok_or("errors is not a list")?;
    assert_eq!(errors.len(), 1, "one refusal: {manifest}");
    assert_eq!(errors[0]["cmd"], "export");
    let message = errors[0]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("`export` is not allowed in a script"),
        "{message}"
    );
    assert!(
        message.contains("`snapshot` writes the export beside the picture"),
        "{message}"
    );
    assert_eq!(
        frame_files(&out)?,
        ["0001-board.json", "0001-board.png", "0001-board.svg"],
        "the run goes on and the picture carries its export"
    );
    Ok(())
}
