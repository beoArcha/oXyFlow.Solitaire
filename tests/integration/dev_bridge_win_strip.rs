//! Integration tests for the `win_strip` dev-bridge command.

use std::fs;

use oxysol_tui::CelebrationId;
use serde_json::{Value, json};

use super::support::program::{bridge_responses, png_size, read_bytes, run_script, stderr_of};

fn as_lines(lines: &[String]) -> Vec<&str> {
    lines.iter().map(String::as_str).collect()
}

#[test]
fn every_win_renders_strip_in_unicode_and_ascii_and_is_deterministic() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("tempdir: {err}"))?;
    for ascii in [false, true] {
        let mode = if ascii { "ascii" } else { "unicode" };
        let mut lines = vec![
            json!({
                "cmd": "start",
                "game": "menu",
                "ascii": ascii,
                "include_state": false,
            })
            .to_string(),
        ];
        for (idx, id) in CelebrationId::ALL.into_iter().enumerate() {
            let name = id.id();
            let svg1 = dir.path().join(format!("{name}-{mode}-1.svg"));
            let svg2 = dir.path().join(format!("{name}-{mode}-2.svg"));
            let mut first_cmd = json!({
                "cmd": "win_strip",
                "id": name,
                "svg_path": svg1.display().to_string(),
            });
            if idx == 0 {
                let png1 = dir.path().join(format!("{name}-{mode}-1.png"));
                first_cmd["png_path"] = json!(png1.display().to_string());
            }
            lines.push(first_cmd.to_string());
            lines.push(
                json!({
                    "cmd": "win_strip",
                    "id": name,
                    "svg_path": svg2.display().to_string(),
                })
                .to_string(),
            );
        }
        lines.push(json!({ "cmd": "quit" }).to_string());
        let (code, responses) = bridge_responses(&["--dev-bridge"], &as_lines(&lines))?;
        assert_eq!(code, 0);
        for (idx, id) in CelebrationId::ALL.into_iter().enumerate() {
            let name = id.id();
            let r1 = &responses[1 + idx * 2];
            let r2 = &responses[2 + idx * 2];
            assert_eq!(r1["ok"], true, "{name} {mode}: {r1}");
            assert_eq!(r2["ok"], true, "{name} {mode}: {r2}");
            assert_eq!(r1["frame_id"], 0, "strip does not advance frame");
            assert_eq!(r1["events"], json!([]));
            assert_eq!(r1["warnings"], json!([]));
            let svg1 = dir.path().join(format!("{name}-{mode}-1.svg"));
            let svg2 = dir.path().join(format!("{name}-{mode}-2.svg"));
            assert_eq!(
                read_bytes(&svg1)?,
                read_bytes(&svg2)?,
                "{name} {mode}: SVG must be deterministic"
            );
            if idx == 0 {
                let png1 = dir.path().join(format!("{name}-{mode}-1.png"));
                let png_bytes = read_bytes(&png1)?;
                assert_eq!(
                    &png_bytes[..8],
                    &[137, 80, 78, 71, 13, 10, 26, 10],
                    "{name} {mode}: PNG magic"
                );
                let (pw, ph) = png_size(&png_bytes);
                assert_eq!(r1["images"][1]["width"], pw);
                assert_eq!(r1["images"][1]["height"], ph);
            }
        }
    }
    Ok(())
}

#[test]
fn strip_sizes_4_8_16_and_reduced_motion_differ_cleanly() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("tempdir: {err}"))?;
    let p_reduced = dir.path().join("reduced.png");
    let p4 = dir.path().join("f4.png");
    let p8 = dir.path().join("f8.png");
    let p16 = dir.path().join("f16.png");
    let s16 = dir.path().join("f16.svg");

    let lines = [
        json!({
            "cmd": "start",
            "game": "menu",
            "reduced_motion": true,
            "include_state": false,
        })
        .to_string(),
        json!({
            "cmd": "win_strip",
            "id": "snowman_bow",
            "frames": 8,
            "png_path": p_reduced.display().to_string(),
        })
        .to_string(),
        json!({
            "cmd": "start",
            "game": "menu",
            "include_state": false,
        })
        .to_string(),
        json!({
            "cmd": "win_strip",
            "id": "snowman_bow",
            "frames": 4,
            "png_path": p4.display().to_string(),
        })
        .to_string(),
        json!({
            "cmd": "win_strip",
            "id": "snowman_bow",
            "frames": 8,
            "png_path": p8.display().to_string(),
        })
        .to_string(),
        json!({
            "cmd": "win_strip",
            "id": "snowman_bow",
            "frames": 16,
            "svg_path": s16.display().to_string(),
            "png_path": p16.display().to_string(),
        })
        .to_string(),
        json!({ "cmd": "quit" }).to_string(),
    ];
    let (code, responses) = bridge_responses(&["--dev-bridge"], &as_lines(&lines))?;
    assert_eq!(code, 0);
    for idx in [1, 3, 4, 5] {
        assert_eq!(responses[idx]["ok"], true, "{idx}: {}", responses[idx]);
    }
    let (wr, hr) = png_size(&read_bytes(&p_reduced)?);
    let (w4, h4) = png_size(&read_bytes(&p4)?);
    let (w8, h8) = png_size(&read_bytes(&p8)?);
    let (w16, h16) = png_size(&read_bytes(&p16)?);
    assert!(wr < w4 && hr < h4, "reduced {wr}x{hr} vs 4 {w4}x{h4}");
    assert!(w4 < w8 && h4 == h8, "4 {w4}x{h4} vs 8 {w8}x{h8}");
    assert!(w8 == w16 && h8 < h16, "8 {w8}x{h8} vs 16 {w16}x{h16}");
    let svg_text = fs::read_to_string(&s16).map_err(|err| format!("read svg: {err}"))?;
    let words: String = svg_text
        .split("<text")
        .skip(1)
        .filter_map(|chunk| chunk.split_once('>').map(|(_, rest)| rest))
        .filter_map(|rest| rest.split_once("</text>").map(|(text, _)| text))
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        words.contains("frame 0 0 ms"),
        "first frame labelled in: {words}"
    );
    assert!(
        words.contains("frame 18 3600 ms"),
        "last frame labelled in: {words}"
    );
    Ok(())
}

#[test]
fn strip_leaves_running_session_and_open_win_untouched_and_works_on_small_terminal()
-> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("tempdir: {err}"))?;
    let p_menu = dir.path().join("menu.png");
    let p_win = dir.path().join("open_win.png");
    let p_small = dir.path().join("small.png");
    let lines = [
        json!({ "cmd": "start", "game": "menu" }).to_string(),
        json!({
            "cmd": "win_strip",
            "id": "snowman_bow",
            "png_path": p_menu.display().to_string(),
        })
        .to_string(),
        json!({ "cmd": "start", "game": "klondike", "seed": 12345 }).to_string(),
        json!({ "cmd": "win", "id": "drum_roll_1" }).to_string(),
        json!({ "cmd": "tick", "ms": 400 }).to_string(),
        json!({ "cmd": "snapshot", "include_text": true, "include_state": true }).to_string(),
        json!({ "cmd": "export" }).to_string(),
        json!({
            "cmd": "win_strip",
            "id": "masks_off",
            "frames": 4,
            "png_path": p_win.display().to_string(),
        })
        .to_string(),
        json!({ "cmd": "snapshot", "include_text": true, "include_state": true }).to_string(),
        json!({ "cmd": "export" }).to_string(),
        json!({ "cmd": "resize", "cols": 80, "rows": 24 }).to_string(),
        json!({
            "cmd": "win_strip",
            "id": "paper_lanterns",
            "frames": 4,
            "png_path": p_small.display().to_string(),
        })
        .to_string(),
        json!({ "cmd": "quit" }).to_string(),
    ];
    let (code, responses) = bridge_responses(&["--dev-bridge"], &as_lines(&lines))?;
    assert_eq!(code, 0);
    assert_eq!(responses[1]["ok"], true, "works on menu without game");
    assert_eq!(responses[7]["ok"], true, "works while another win is open");
    assert_eq!(responses[7]["frame_id"], responses[5]["frame_id"]);
    assert_eq!(responses[8]["frame_id"], responses[5]["frame_id"]);
    assert_eq!(responses[8]["state"], responses[5]["state"]);
    assert_eq!(responses[8]["text_frame"], responses[5]["text_frame"]);
    assert_eq!(responses[9]["export"], responses[6]["export"]);
    assert_eq!(
        responses[11]["ok"], true,
        "works below minimum terminal size"
    );
    Ok(())
}

#[test]
fn strip_refusals_report_clear_errors() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("tempdir: {err}"))?;
    let same = dir.path().join("same.png").display().to_string();
    let lines = [
        json!({ "cmd": "win_strip", "id": "snowman_bow", "png_path": same }).to_string(),
        json!({ "cmd": "start", "game": "menu" }).to_string(),
        json!({ "cmd": "win_strip", "id": "nope", "png_path": same }).to_string(),
        json!({ "cmd": "win_strip", "id": "snowman_bow", "frames": 5, "png_path": same })
            .to_string(),
        json!({ "cmd": "win_strip", "id": "snowman_bow" }).to_string(),
        json!({
            "cmd": "win_strip",
            "id": "snowman_bow",
            "svg_path": same,
            "png_path": same,
        })
        .to_string(),
        json!({ "cmd": "win_strip", "id": "snowman_bow", "scale": 5, "png_path": same })
            .to_string(),
        json!({ "cmd": "quit" }).to_string(),
    ];
    let (code, responses) = bridge_responses(&["--dev-bridge"], &as_lines(&lines))?;
    assert_eq!(code, 0);
    assert_eq!(
        responses[0]["error"],
        "no session started; send `start` first"
    );
    let bad_id = responses[2]["error"].as_str().unwrap_or_default();
    assert!(
        bad_id.starts_with("unknown win `nope`; valid wins are: "),
        "{bad_id}"
    );
    for id in CelebrationId::ALL {
        assert!(bad_id.contains(id.id()), "missing {} in {bad_id}", id.id());
    }
    assert_eq!(
        responses[3]["error"],
        "invalid frame count `5`; valid counts are: 4, 8, 16"
    );
    assert_eq!(
        responses[4]["error"],
        "win_strip needs at least one output: `svg_path` or `png_path`"
    );
    assert!(
        responses[5]["error"]
            .as_str()
            .unwrap_or_default()
            .contains("two outputs name the same file"),
        "{}",
        responses[5]
    );
    assert!(
        responses[6]["error"]
            .as_str()
            .unwrap_or_default()
            .contains("scale must be from 1 to 4"),
        "{}",
        responses[6]
    );
    Ok(())
}

#[test]
fn win_strips_scenario_runs_cleanly() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("tempdir: {err}"))?;
    let scenario = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("dev")
        .join("scenarios")
        .join("win_strips.jsonl");
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &["--dev-viewport", "100x30"])?;
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["errors"], json!([]));
    assert!(
        manifest["frames"].as_array().is_some_and(|f| f.len() == 3),
        "{manifest}"
    );
    Ok(())
}
