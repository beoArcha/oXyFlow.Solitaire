//! The `play` command of the dev bridge: one move by the code the export writes (P8-78).

use serde_json::Value;

use super::support::program::{
    bridge_responses, frame_files, read_json, run_script, stderr_of, write_scenario,
};

/// The moves of Pyramid Relaxed, seed 2, from the deal to the win: found once by a greedy run over
/// the codes of the export, then frozen here. Every one is checked against the `legal_moves` of the
/// export of its own step, so the list cannot drift away from what the game offers. The MCP session
/// test plays the same list, so it lives here once.
pub(super) const PYRAMID_WIN: [&str; 39] = [
    "S-P7.3",
    "P7.4-P7.5",
    "S-P7.1",
    "P6.4-P7.2",
    "S-P6.1",
    "S-P6.2",
    "S-",
    "P5.1-P7.6",
    "S",
    "S-",
    "S",
    "S",
    "S-P7.7",
    "P6.3-P6.6",
    "S-P5.2",
    "P4.1-",
    "S",
    "S-W",
    "S",
    "S",
    "S-",
    "S-P5.3",
    "S-W",
    "S-P6.5",
    "W-P5.5",
    "S",
    "S",
    "S-P5.4",
    "S",
    "S-P4.2",
    "S",
    "S-P3.1",
    "S-P4.3",
    "P3.2-P4.4",
    "S-P2.1",
    "S",
    "S-P3.3",
    "S-P2.2",
    "W-P1.1",
];

/// The lines of one bridge run that deals Pyramid seed 2 and plays the winning codes, with an export
/// before each move, and no `quit`.
fn pyramid_win_lines() -> Vec<String> {
    let mut lines = vec![r#"{"cmd":"start","game":"pyramid","seed":2}"#.to_owned()];
    for code in PYRAMID_WIN {
        lines.push(r#"{"cmd":"export"}"#.to_owned());
        lines.push(format!(r#"{{"cmd":"play","code":"{code}"}}"#));
    }
    lines
}

fn as_lines(lines: &[String]) -> Vec<&str> {
    lines.iter().map(String::as_str).collect()
}

fn legal_moves(response: &Value) -> Vec<String> {
    let Some(text) = response["export"].as_str() else {
        return Vec::new();
    };
    let Ok(export) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    export["legal_moves"]
        .as_array()
        .map(|codes| {
            codes
                .iter()
                .filter_map(|code| code.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn has_event(response: &Value, kind: &str) -> bool {
    response["events"]
        .as_array()
        .is_some_and(|events| events.iter().any(|event| event["kind"] == kind))
}

#[test]
fn a_won_game_is_played_to_its_end_only_with_codes_from_the_export() -> Result<(), String> {
    let mut lines = pyramid_win_lines();
    lines.push(r#"{"cmd":"quit"}"#.to_owned());
    let (code, responses) = bridge_responses(&["--dev-bridge"], &as_lines(&lines))?;
    assert_eq!(code, 0);

    for (at, expected) in PYRAMID_WIN.iter().enumerate() {
        let step = 1 + at * 2;
        let export = &responses[step];
        assert_eq!(export["ok"], true, "{export}");
        let offered = legal_moves(export);
        assert!(
            offered.iter().any(|code| code == expected),
            "step {at}: `{expected}` is not in {offered:?}"
        );
        let played = &responses[step + 1];
        assert_eq!(played["ok"], true, "step {at}: {played}");
        assert!(has_event(played, "move_applied"), "step {at}: {played}");
        assert_eq!(played["frame_id"], at + 1, "one frame per played move");
        assert_eq!(played["state"]["game_stats"]["moves"], at + 1);
    }

    let last = &responses[1 + PYRAMID_WIN.len() * 2];
    assert_eq!(last["state"]["game_stats"]["won"], true);
    assert_eq!(last["state"]["active_overlay"], "win");
    Ok(())
}

#[test]
fn a_won_game_refuses_another_move_and_changes_nothing() -> Result<(), String> {
    let mut lines = pyramid_win_lines();
    lines.push(r#"{"cmd":"snapshot"}"#.to_owned());
    let won_state = lines.len() - 1;
    lines.push(r#"{"cmd":"play","code":"S"}"#.to_owned());
    lines.push(r#"{"cmd":"quit"}"#.to_owned());
    let (code, responses) = bridge_responses(&["--dev-bridge"], &as_lines(&lines))?;
    assert_eq!(code, 0);

    let refused = &responses[won_state + 1];
    assert_eq!(refused["ok"], false);
    assert_eq!(refused["error"], "the game is won");
    assert_eq!(
        refused["frame_id"], responses[won_state]["frame_id"],
        "no frame was drawn"
    );
    assert_eq!(refused["state"], responses[won_state]["state"]);
    Ok(())
}

#[test]
fn an_unreadable_code_fails_with_the_notation_error_and_changes_nothing() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"play","code":"T2-"}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);

    let refused = &responses[2];
    assert_eq!(refused["ok"], false);
    assert_eq!(refused["frame_id"], 0, "nothing was stepped");
    let error = refused["error"].as_str().unwrap_or_default();
    assert!(
        error.starts_with("the move code `T2-` cannot be read: "),
        "the code is named and the notation reason follows: {error}"
    );
    assert!(error.contains("is not a move code"), "{error}");
    assert_eq!(refused["state"], responses[1]["state"]);
    assert_eq!(responses[3]["state"], responses[1]["state"]);
    Ok(())
}

#[test]
fn an_illegal_move_fails_with_the_reason_of_the_engine_and_changes_nothing() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"play","code":"W-T1"}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);

    let refused = &responses[2];
    assert_eq!(refused["ok"], false);
    assert_eq!(refused["frame_id"], 0);
    let error = refused["error"].as_str().unwrap_or_default();
    assert!(
        error.starts_with("`W-T1` cannot be played: "),
        "the code is named and the engine reason follows: {error}"
    );
    assert!(error.contains("has no cards to move"), "{error}");
    assert_eq!(refused["state"], responses[1]["state"]);
    assert_eq!(responses[3]["state"], responses[1]["state"]);
    Ok(())
}

#[test]
fn a_play_outside_the_board_names_the_screen_in_the_way() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"play","code":"S"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    let refused = &responses[1];
    assert_eq!(refused["ok"], false);
    assert_eq!(
        refused["error"],
        "play works only on the board; the main menu is shown now"
    );
    assert_eq!(refused["frame_id"], 0);
    Ok(())
}

#[test]
fn a_play_while_the_game_is_paused_says_so_and_changes_nothing() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"key","key":"p"}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"play","code":"S"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    let refused = &responses[3];
    assert_eq!(refused["ok"], false);
    assert_eq!(
        refused["error"],
        "the game is paused; close the pause dialog first"
    );
    assert_eq!(refused["state"], responses[2]["state"]);
    assert_eq!(
        refused["frame_id"], responses[2]["frame_id"],
        "no frame was drawn"
    );
    Ok(())
}

#[test]
fn a_play_with_a_dialog_open_names_the_dialog_and_changes_nothing() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"key","key":"o"}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"play","code":"S"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    let refused = &responses[3];
    assert_eq!(refused["ok"], false);
    assert_eq!(
        refused["error"],
        "the quick options window is open; it has to be closed first"
    );
    assert_eq!(refused["state"], responses[2]["state"]);
    Ok(())
}

#[test]
fn a_play_under_the_size_notice_says_so_and_changes_nothing() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"resize","cols":80,"rows":24}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"play","code":"S"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    let refused = &responses[3];
    assert_eq!(refused["ok"], false);
    assert_eq!(
        refused["error"],
        "the terminal is smaller than the game's minimum of 100x30; nothing can be played on it"
    );
    assert_eq!(refused["state"], responses[2]["state"]);
    Ok(())
}

#[test]
fn a_play_while_the_quit_question_is_open_says_so_and_changes_nothing() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"key","key":"c","modifiers":["ctrl"]}"#,
            r#"{"cmd":"snapshot"}"#,
            r#"{"cmd":"play","code":"S"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    let refused = &responses[3];
    assert_eq!(refused["ok"], false);
    assert_eq!(
        refused["error"],
        "the quit question is open; answer it first"
    );
    assert_eq!(refused["state"], responses[2]["state"]);
    Ok(())
}

#[test]
fn a_played_code_moves_exactly_like_the_same_move_by_key() -> Result<(), String> {
    let script = |move_line: &'static str| {
        vec![
            r#"{"cmd":"start","game":"klondike","seed":12345}"#.to_owned(),
            move_line.to_owned(),
            r#"{"cmd":"snapshot"}"#.to_owned(),
            r#"{"cmd":"key","key":"u"}"#.to_owned(),
            r#"{"cmd":"snapshot"}"#.to_owned(),
            r#"{"cmd":"key","key":"Esc"}"#.to_owned(),
            r#"{"cmd":"quit"}"#.to_owned(),
        ]
    };
    let by_key = script(r#"{"cmd":"key","key":"s","include_text":true}"#);
    let by_code = script(r#"{"cmd":"play","code":"S","include_text":true}"#);
    let (key_code, key_responses) = bridge_responses(&["--dev-bridge"], &as_lines(&by_key))?;
    let (code_code, code_responses) = bridge_responses(&["--dev-bridge"], &as_lines(&by_code))?;
    assert_eq!(key_code, 0);
    assert_eq!(code_code, 0);
    assert_eq!(key_responses.len(), code_responses.len());

    for (at, (by_key, by_code)) in key_responses.iter().zip(&code_responses).enumerate() {
        assert_eq!(by_code["ok"], by_key["ok"], "line {at}");
        assert_eq!(by_code["frame_id"], by_key["frame_id"], "line {at}");
        assert_eq!(by_code["state"], by_key["state"], "line {at}");
        assert_eq!(by_code["events"], by_key["events"], "line {at}");
        assert_eq!(by_code["text_frame"], by_key["text_frame"], "line {at}");
    }

    let played = &code_responses[1];
    assert!(has_event(played, "move_applied"));
    assert_eq!(played["state"]["game_stats"]["moves"], 1);
    let undone = &code_responses[3];
    assert_eq!(undone["state"]["game_stats"]["moves"], 0, "undo works");
    assert_eq!(
        code_responses[5]["state"]["actions"][0]["available"], true,
        "the game was saved and Resume offers it"
    );
    Ok(())
}

#[test]
fn a_script_plays_a_code_and_refuses_a_capture_on_it() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "play.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"play","code":"S"}"#,
            r#"{"cmd":"snapshot","name":"after-stock"}"#,
            r#"{"cmd":"play","code":"S","capture":{"png_path":"stock.png"}}"#,
            r#"{"cmd":"snapshot","name":"after-refusal"}"#,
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
    assert_eq!(errors[0]["cmd"], "play");
    let message = errors[0]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("`capture` is not allowed in a script"),
        "{message}"
    );
    assert_eq!(
        frame_files(&out)?,
        [
            "0001-after-stock.json",
            "0001-after-stock.png",
            "0001-after-stock.svg",
            "0002-after-refusal.json",
            "0002-after-refusal.png",
            "0002-after-refusal.svg"
        ],
        "the run goes on and the play without a capture still moved"
    );
    let frames = manifest["frames"].as_array().ok_or("frames is a list")?;
    assert_eq!(
        frames[1]["frame_id"], frames[0]["frame_id"],
        "the refused play lost no frame"
    );
    Ok(())
}

/// Runs a scenario and answers its manifest.
fn manifest_of(dir: &std::path::Path, name: &str, lines: &[&str]) -> Result<Value, String> {
    let scenario = write_scenario(dir, name, lines)?;
    let out = dir.join(name.replace('.', "-"));
    let output = run_script(&scenario, &out, &[])?;
    assert!(
        output.status.code().is_some(),
        "stderr: {}",
        stderr_of(&output)
    );
    read_json(&out.join("manifest.json"))
}

#[test]
fn a_refused_play_records_no_findings_of_the_frame_it_did_not_draw() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let warned = [
        r#"{"cmd":"start","game":"klondike","seed":12345,"cols":200,"rows":60}"#,
        r#"{"cmd":"key","key":"Right"}"#,
        r#"{"cmd":"key","key":"Right"}"#,
        r#"{"cmd":"key","key":"Right"}"#,
        r#"{"cmd":"key","key":"Right"}"#,
        r#"{"cmd":"key","key":"Right"}"#,
        r#"{"cmd":"key","key":"Right"}"#,
        r#"{"cmd":"key","key":"Tab"}"#,
        r#"{"cmd":"mouse","action":"right_click","x":170,"y":37}"#,
        r#"{"cmd":"key","key":"Esc"}"#,
        r#"{"cmd":"key","key":"Esc"}"#,
        r#"{"cmd":"quit"}"#,
    ];
    let mut refused_lines = warned.to_vec();
    refused_lines.insert(warned.len() - 1, r#"{"cmd":"play","code":"S"}"#);

    let control = manifest_of(dir.path(), "control.jsonl", &warned)?;
    let refused = manifest_of(dir.path(), "refused.jsonl", &refused_lines)?;

    let findings = control["warnings"].as_array().ok_or("warnings is a list")?;
    assert!(
        !findings.is_empty(),
        "the scenario has to draw a frame with a layout finding: {control}"
    );
    assert_eq!(
        refused["warnings"], control["warnings"],
        "a refused play draws no frame, so it adds no finding"
    );
    let errors = refused["errors"].as_array().ok_or("errors is a list")?;
    assert_eq!(errors.len(), 1, "one refused play: {refused}");
    assert_eq!(errors[0]["cmd"], "play");
    assert_eq!(
        errors[0]["message"],
        "play works only on the board; the main menu is shown now"
    );
    Ok(())
}
