//! The `win` command of the dev bridge: opening any celebration screen by id without winning.

use oxysol_tui::i18n::{Locale, t_in};
use oxysol_tui::{CelebrationId, celebration_info};
use serde_json::{Value, json};

use super::dev_bridge_play::PYRAMID_WIN;
use super::support::program::{
    bridge_responses, frame_files, read_json, run_script, stderr_of, write_scenario,
};

fn as_lines(lines: &[String]) -> Vec<&str> {
    lines.iter().map(String::as_str).collect()
}

fn has_event(response: &Value, kind: &str) -> bool {
    response["events"]
        .as_array()
        .is_some_and(|events| events.iter().any(|event| event["kind"] == kind))
}

fn win_command_lines(ascii: bool, reduced_motion: bool, sound: bool) -> Vec<String> {
    let mut lines = vec![
        json!({
            "cmd": "start",
            "game": "klondike",
            "seed": 12345,
            "ascii": ascii,
            "reduced_motion": reduced_motion,
            "sound": sound,
            "include_state": true,
        })
        .to_string(),
    ];
    for celebration in CelebrationId::ALL {
        let info = celebration_info(celebration);
        lines.push(
            json!({
                "cmd": "win",
                "id": info.id.id(),
                "include_text": true,
                "include_state": true,
            })
            .to_string(),
        );
        if !reduced_motion {
            let mid = info.duration_ms / 2;
            lines.push(
                json!({
                    "cmd": "tick",
                    "ms": mid,
                    "include_state": true,
                })
                .to_string(),
            );
            lines.push(
                json!({
                    "cmd": "tick",
                    "ms": info.duration_ms.saturating_sub(mid),
                    "include_state": true,
                })
                .to_string(),
            );
        }
        lines.push(json!({"cmd": "key", "key": "Esc", "include_state": true}).to_string());
    }
    lines.push(json!({"cmd": "quit"}).to_string());
    lines
}

fn assert_win_combo(ascii: bool, reduced_motion: bool, sound: bool) -> Result<(), String> {
    let lines = win_command_lines(ascii, reduced_motion, sound);
    let (code, responses) = bridge_responses(&["--dev-bridge"], &as_lines(&lines))?;
    assert_eq!(code, 0);
    let mut idx = 1;
    let mut expected_frame = 1u64;
    for celebration in CelebrationId::ALL {
        let info = celebration_info(celebration);
        let label = format!(
            "{} ascii={ascii} reduced={reduced_motion} sound={sound}",
            info.id.id()
        );
        let opened = &responses[idx];
        assert_eq!(opened["ok"], true, "{label}: {opened}");
        assert_eq!(opened["frame_id"], expected_frame, "{label}");
        assert_eq!(opened["state"]["active_overlay"], "win", "{label}");
        assert!(!has_event(opened, "game_won"), "{label}: {opened}");
        let win = &opened["state"]["win"];
        assert_eq!(win["id"], info.id.id(), "{label}");
        assert_eq!(win["frames"], info.frames, "{label}");
        let caption = t_in(Locale::EnUs, info.caption_key);
        let text = opened["text_frame"].as_str().unwrap_or_default();
        assert!(text.contains(caption.as_ref()), "{label}: missing caption");
        let has_slider = text.contains("Win music");
        assert_eq!(has_slider, sound, "{label}: sound slider mismatch");
        expected_frame += 1;
        idx += 1;

        if reduced_motion {
            assert_eq!(win["frame"], info.frames - 1, "{label}");
            assert_eq!(win["done"], true, "{label}");
        } else {
            assert_eq!(win["frame"], 0, "{label}");
            assert_eq!(win["done"], false, "{label}");
            let mid = &responses[idx];
            assert_eq!(mid["ok"], true, "{label}: {mid}");
            let mid_frame = mid["state"]["win"]["frame"].as_u64().unwrap_or(0);
            assert!(
                mid_frame > 0 && mid_frame < u64::try_from(info.frames - 1).unwrap_or(0),
                "{label}: expected middle frame, got {mid_frame} of {}",
                info.frames
            );
            assert_eq!(mid["state"]["win"]["done"], false, "{label}");
            expected_frame += 1;
            idx += 1;

            let end = &responses[idx];
            assert_eq!(end["ok"], true, "{label}: {end}");
            assert_eq!(end["state"]["win"]["frame"], info.frames - 1, "{label}");
            assert_eq!(end["state"]["win"]["done"], true, "{label}");
            expected_frame += 1;
            idx += 1;
        }

        let closed = &responses[idx];
        assert_eq!(closed["ok"], true, "{label}: {closed}");
        assert_eq!(closed["state"]["active_overlay"], Value::Null, "{label}");
        assert_eq!(closed["state"]["win"], Value::Null, "{label}");
        assert_eq!(closed["state"]["screen"], "board", "{label}");
        assert_eq!(closed["state"]["game_stats"]["won"], false, "{label}");
        expected_frame += 1;
        idx += 1;
    }
    Ok(())
}

#[test]
fn every_win_opens_in_unicode_ascii_and_reduced_motion_with_and_without_sound() -> Result<(), String>
{
    for ascii in [false, true] {
        for reduced_motion in [false, true] {
            for sound in [false, true] {
                assert_win_combo(ascii, reduced_motion, sound)?;
            }
        }
    }
    Ok(())
}

#[test]
fn win_runs_are_deterministic() -> Result<(), String> {
    let script = [
        r#"{"cmd":"start","game":"klondike","seed":12345,"sound":true}"#,
        r#"{"cmd":"win","id":"snowman_bow","include_text":true}"#,
        r#"{"cmd":"tick","ms":1600,"include_text":true}"#,
        r#"{"cmd":"key","key":"Esc"}"#,
        r#"{"cmd":"key","key":"Esc"}"#,
        r#"{"cmd":"win","id":"masks_off","include_text":true}"#,
        r#"{"cmd":"quit"}"#,
    ];
    let (c1, r1) = bridge_responses(&["--dev-bridge"], &script)?;
    let (c2, r2) = bridge_responses(&["--dev-bridge"], &script)?;
    assert_eq!(c1, 0);
    assert_eq!(c2, 0);
    assert_eq!(r1, r2);
    Ok(())
}

#[test]
fn unknown_win_id_lists_all_valid_ids_and_changes_nothing() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"win","id":"nope"}"#,
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"win","id":"nope"}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    for (idx, expected_frame) in [(0, Value::Null), (3, json!(0))] {
        let refused = &responses[idx];
        assert_eq!(refused["ok"], false, "{refused}");
        assert_eq!(refused["frame_id"], expected_frame);
        let error = refused["error"].as_str().unwrap_or_default();
        assert!(
            error.starts_with("unknown win `nope`; valid wins are: "),
            "{error}"
        );
        for id in CelebrationId::ALL {
            assert!(error.contains(id.id()), "missing `{}` in {error}", id.id());
        }
    }
    assert_eq!(responses[4]["frame_id"], responses[2]["frame_id"]);
    assert_eq!(responses[4]["state"], responses[2]["state"]);
    Ok(())
}

#[test]
fn win_refusals_leave_state_frame_and_warnings_unchanged() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"win","id":"snowman_bow"}"#,
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"win","id":"snowman_bow"}"#,
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"key","key":"p"}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"win","id":"snowman_bow"}"#,
            r#"{"cmd":"key","key":"Esc"}"#,
            r#"{"cmd":"key","key":"o"}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"win","id":"snowman_bow"}"#,
            r#"{"cmd":"key","key":"Esc"}"#,
            r#"{"cmd":"key","key":"c","modifiers":["ctrl"]}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"win","id":"snowman_bow"}"#,
            r#"{"cmd":"start","game":"klondike","seed":12345,"cols":160,"rows":40}"#,
            r#"{"cmd":"key","key":"?"}"#,
            r#"{"cmd":"key","key":"Tab"}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"win","id":"snowman_bow"}"#,
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"resize","cols":80,"rows":24}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"win","id":"snowman_bow"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["ok"], false);
    assert_eq!(
        responses[0]["error"],
        "no session started; send `start` first"
    );

    let cases = [
        (
            3,
            2,
            "win works only on the board; the main menu is shown now",
        ),
        (7, 6, "the game is paused; close the pause dialog first"),
        (
            11,
            10,
            "the quick options window is open; it has to be closed first",
        ),
        (15, 14, "the quit question is open; answer it first"),
        (20, 19, "the help window is open; it has to be closed first"),
        (
            24,
            23,
            "the terminal is smaller than the game's minimum of 100x30; no win can be shown on it",
        ),
    ];
    for (refused_idx, before_idx, expected_err) in cases {
        let refused = &responses[refused_idx];
        let before = &responses[before_idx];
        assert_eq!(refused["ok"], false, "{refused}");
        assert_eq!(refused["error"], expected_err, "{refused}");
        assert_eq!(refused["frame_id"], before["frame_id"], "{refused}");
        assert_eq!(refused["state"], before["state"], "{refused}");
        assert_eq!(refused["warnings"], json!([]), "{refused}");
    }
    Ok(())
}

#[test]
fn preview_win_does_not_affect_picker_stats_history_achievements_saves_or_export()
-> Result<(), String> {
    let mut control_lines = vec![
        r#"{"cmd":"start","game":"pyramid","seed":2}"#.to_owned(),
        r#"{"cmd":"export"}"#.to_owned(),
    ];
    for code in PYRAMID_WIN {
        control_lines.push(format!(r#"{{"cmd":"play","code":"{code}"}}"#));
    }
    control_lines.push(r#"{"cmd":"quit"}"#.to_owned());

    let mut preview_lines = vec![
        r#"{"cmd":"start","game":"pyramid","seed":2}"#.to_owned(),
        r#"{"cmd":"export"}"#.to_owned(),
        r#"{"cmd":"win","id":"snowman_bow"}"#.to_owned(),
        r#"{"cmd":"tick","ms":1000}"#.to_owned(),
        r#"{"cmd":"key","key":"Esc"}"#.to_owned(),
        r#"{"cmd":"key","key":"Esc"}"#.to_owned(),
        r#"{"cmd":"win","id":"masks_off"}"#.to_owned(),
        r#"{"cmd":"key","key":"Esc"}"#.to_owned(),
        r#"{"cmd":"key","key":"Esc"}"#.to_owned(),
        r#"{"cmd":"export"}"#.to_owned(),
        r#"{"cmd":"key","key":"Esc"}"#.to_owned(),
        r#"{"cmd":"action","id":"stats","include_text":true}"#.to_owned(),
        r#"{"cmd":"key","key":"Esc"}"#.to_owned(),
        r#"{"cmd":"action","id":"achievements","include_text":true}"#.to_owned(),
        r#"{"cmd":"key","key":"Esc"}"#.to_owned(),
        r#"{"cmd":"action","id":"resume"}"#.to_owned(),
    ];
    for code in PYRAMID_WIN {
        preview_lines.push(format!(r#"{{"cmd":"play","code":"{code}"}}"#));
    }
    preview_lines.push(r#"{"cmd":"quit"}"#.to_owned());

    let (c1, r1) = bridge_responses(&["--dev-bridge"], &as_lines(&control_lines))?;
    let (c2, r2) = bridge_responses(&["--dev-bridge"], &as_lines(&preview_lines))?;
    assert_eq!(c1, 0);
    assert_eq!(c2, 0);

    assert_eq!(r2[9]["export"], r2[1]["export"], "export unchanged");
    assert_eq!(
        r2[8]["state"]["game_stats"]["moves"], 0,
        "moves unchanged after closing preview"
    );
    assert_eq!(r2[8]["state"]["game_stats"]["won"], false);
    assert!(!has_event(&r2[2], "game_won"));

    let stats_text = r2[11]["text_frame"].as_str().unwrap_or_default();
    assert!(
        !stats_text.contains("Won"),
        "no win in stats:\n{stats_text}"
    );
    let ach_text = r2[13]["text_frame"].as_str().unwrap_or_default();
    assert!(
        ach_text.contains("Not yet"),
        "no win achievement earned:\n{ach_text}"
    );
    assert_eq!(r2[15]["ok"], true, "saved game resumed cleanly: {}", r2[15]);

    let real_control = &r1[2 + PYRAMID_WIN.len() - 1];
    let real_preview = &r2[16 + PYRAMID_WIN.len() - 1];
    assert_eq!(real_control["state"]["game_stats"]["won"], true);
    assert_eq!(real_preview["state"]["game_stats"]["won"], true);
    assert_eq!(real_control["state"]["active_overlay"], "win");
    assert_eq!(real_preview["state"]["active_overlay"], "win");
    assert!(has_event(real_control, "game_won"));
    assert!(has_event(real_preview, "game_won"));
    assert_eq!(
        real_preview["state"]["win"], real_control["state"]["win"],
        "picker chose the exact same real win"
    );
    assert_eq!(real_control["state"]["win"]["frame"], 0);
    assert_eq!(real_control["state"]["win"]["done"], false);
    assert!(real_control["state"]["win"]["frames"].as_u64().unwrap_or(0) > 1);
    Ok(())
}

#[test]
fn a_script_runs_win_and_refuses_capture_on_it() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "win.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"win","id":"snowman_bow"}"#,
            r#"{"cmd":"snapshot","name":"first"}"#,
            r#"{"cmd":"win","id":"masks_off","capture":{"png_path":"x.png"}}"#,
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
    let errors = manifest["errors"].as_array().ok_or("errors is a list")?;
    assert_eq!(errors.len(), 1, "{manifest}");
    assert_eq!(errors[0]["cmd"], "win");
    assert!(
        errors[0]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("`capture` is not allowed in a script"),
        "{manifest}"
    );
    assert_eq!(
        frame_files(&out)?,
        ["0001-first.json", "0001-first.png", "0001-first.svg"]
    );
    Ok(())
}

#[test]
fn win_reports_piece_position_with_sound_and_marks_no_sound_without_it() -> Result<(), String> {
    let lines = [
        r#"{"cmd":"start","game":"klondike","seed":12345,"sound":true,"include_state":true}"#,
        r#"{"cmd":"win","id":"paper_lanterns","include_state":true}"#,
        r#"{"cmd":"tick","ms":1200,"include_state":true}"#,
        r#"{"cmd":"tick","ms":800,"include_state":true}"#,
        r#"{"cmd":"key","key":"Esc","include_state":true}"#,
        r#"{"cmd":"tick","ms":500,"include_state":true}"#,
        r#"{"cmd":"key","key":"Esc","include_state":true}"#,
        r#"{"cmd":"win","id":"trumpets_1","include_state":true}"#,
        r#"{"cmd":"tick","ms":20000,"include_state":true}"#,
        r#"{"cmd":"tick","ms":1000,"include_state":true}"#,
        r#"{"cmd":"key","key":"Esc","include_state":true}"#,
        r#"{"cmd":"start","game":"klondike","seed":12345,"sound":false,"include_state":true}"#,
        r#"{"cmd":"win","id":"paper_lanterns","include_state":true}"#,
        r#"{"cmd":"tick","ms":1200,"include_state":true}"#,
        r#"{"cmd":"quit"}"#,
    ];
    let (code, responses) = bridge_responses(&["--dev-bridge"], &lines)?;
    assert_eq!(code, 0);

    let opened = &responses[1]["state"]["win"];
    assert_eq!(opened["sound"], true);
    assert_eq!(opened["piece"]["id"], "paper_lanterns");
    assert_eq!(opened["piece"]["title"], "Paper Lanterns over Still Water");
    assert_eq!(opened["piece"]["length_ms"], 14_400);
    assert_eq!(opened["piece"]["position_ms"], 0);
    assert_eq!(opened["piece"]["playing"], true);

    let tick_1 = &responses[2]["state"]["win"];
    assert_eq!(tick_1["piece"]["position_ms"], 1_200);
    assert_eq!(tick_1["piece"]["playing"], true);

    let tick_2 = &responses[3]["state"]["win"];
    assert_eq!(tick_2["piece"]["position_ms"], 2_000);
    assert_eq!(tick_2["piece"]["playing"], true);

    let skipped = &responses[4]["state"]["win"];
    assert_eq!(skipped["done"], true);
    assert_eq!(skipped["piece"]["position_ms"], 2_000);
    assert_eq!(skipped["piece"]["playing"], false);

    let after_skip = &responses[5]["state"]["win"];
    assert_eq!(after_skip["piece"]["position_ms"], 2_000);
    assert_eq!(after_skip["piece"]["playing"], false);

    assert_eq!(responses[6]["state"]["win"], Value::Null);

    let trumpets_open = &responses[7]["state"]["win"];
    assert_eq!(trumpets_open["piece"]["id"], "trumpets_1");
    assert_eq!(trumpets_open["piece"]["position_ms"], 0);
    let length_ms = trumpets_open["piece"]["length_ms"].as_u64().unwrap_or(0);
    assert_eq!(length_ms, 13_695);

    let trumpets_end = &responses[8]["state"]["win"];
    assert_eq!(trumpets_end["piece"]["position_ms"], length_ms);
    assert_eq!(trumpets_end["piece"]["playing"], false);

    let trumpets_after = &responses[9]["state"]["win"];
    assert_eq!(trumpets_after["piece"]["position_ms"], length_ms);
    assert_eq!(trumpets_after["piece"]["playing"], false);

    assert_eq!(responses[10]["state"]["win"], Value::Null);

    let silent_open = &responses[12]["state"]["win"];
    assert_eq!(silent_open["sound"], false);
    assert_eq!(silent_open["piece"], Value::Null);

    let silent_tick = &responses[13]["state"]["win"];
    assert_eq!(silent_tick["sound"], false);
    assert_eq!(silent_tick["piece"], Value::Null);
    Ok(())
}

#[test]
fn every_win_with_sound_names_a_piece_with_the_same_id() -> Result<(), String> {
    let mut lines =
        vec![json!({"cmd": "start", "game": "klondike", "seed": 12345, "sound": true}).to_string()];
    for celebration in CelebrationId::ALL {
        lines.push(json!({"cmd": "win", "id": celebration.id()}).to_string());
        lines.push(json!({"cmd": "key", "key": "Esc"}).to_string());
        lines.push(json!({"cmd": "key", "key": "Esc"}).to_string());
    }
    lines.push(json!({"cmd": "quit"}).to_string());
    let (code, responses) = bridge_responses(&["--dev-bridge"], &as_lines(&lines))?;
    assert_eq!(code, 0);

    for (index, celebration) in CelebrationId::ALL.into_iter().enumerate() {
        let win = &responses[1 + index * 3]["state"]["win"];
        assert_eq!(win["id"], celebration.id());
        assert_eq!(win["sound"], true);
        assert_eq!(win["piece"]["id"], celebration.id());
        assert!(
            win["piece"]["length_ms"].as_u64().unwrap_or(0) > 0,
            "{}",
            celebration.id()
        );
        assert!(
            !win["piece"]["title"]
                .as_str()
                .unwrap_or_default()
                .is_empty(),
            "{}",
            celebration.id()
        );
    }
    Ok(())
}
