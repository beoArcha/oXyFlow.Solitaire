//! The layout warnings of a command that steps several frames (O-165): a script reads the same
//! findings whether it presses the keys itself or reaches the screen with one command.

use super::support::program::{bridge_responses, read_json, run_script, stderr_of, write_scenario};

fn warning_codes(response: &serde_json::Value) -> Vec<&str> {
    response["warnings"]
        .as_array()
        .map(|warnings| {
            warnings
                .iter()
                .filter_map(|warning| warning["code"].as_str())
                .collect()
        })
        .unwrap_or_default()
}

const DOCKED_HELP: [&str; 6] = [
    r#"{"cmd":"start","game":"menu","cols":160,"rows":50,"include_state":false}"#,
    r#"{"cmd":"action","id":"new_game_from_seed","include_state":false}"#,
    r#"{"cmd":"key","key":"Enter","include_state":false}"#,
    r#"{"cmd":"key","key":"?","include_state":false}"#,
    r#"{"cmd":"key","key":"d","include_state":false}"#,
    r#"{"cmd":"key","key":"F6","include_state":false}"#,
];

#[test]
fn a_command_reports_the_findings_of_every_frame_it_drew_once() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            DOCKED_HELP[0],
            DOCKED_HELP[1],
            DOCKED_HELP[2],
            DOCKED_HELP[3],
            DOCKED_HELP[4],
            DOCKED_HELP[5],
            r#"{"cmd":"mouse","action":"double_click","x":110,"y":5,"include_state":false}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert!(responses.iter().all(|response| response["ok"] == true));

    let clicked = &responses[6];
    assert_eq!(
        warning_codes(clicked),
        ["DUAL_ACTIVE_FOCUS"],
        "the four frames of the double click all show the dock and the seed list with primary focus, \
         and the finding is reported once"
    );
    assert_eq!(
        clicked["warnings"][0]["frame_id"],
        responses[5]["frame_id"]
            .as_u64()
            .map_or(0, |frame| frame + 1),
        "it is the first frame of the command, not the last one: {clicked}"
    );
    Ok(())
}

#[test]
fn a_script_records_the_findings_of_every_frame_of_a_command() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "warnings.jsonl",
        &[
            r#"{"cmd":"start","game":"menu","cols":160,"rows":50}"#,
            r#"{"cmd":"action","id":"new_game_from_seed"}"#,
            r#"{"cmd":"key","key":"Enter"}"#,
            r#"{"cmd":"key","key":"?"}"#,
            r#"{"cmd":"key","key":"d"}"#,
            r#"{"cmd":"key","key":"F6"}"#,
            r#"{"cmd":"mouse","action":"double_click","x":110,"y":5}"#,
            r#"{"cmd":"quit"}"#,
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
    let warnings = manifest["warnings"]
        .as_array()
        .ok_or("missing manifest warnings")?;
    let frames: Vec<u64> = warnings
        .iter()
        .filter(|warning| warning["code"] == "DUAL_ACTIVE_FOCUS")
        .filter_map(|warning| warning["frame_id"].as_u64())
        .collect();
    assert_eq!(
        frames,
        [6, 7],
        "the focus key and the first frame of the click: {warnings:?}"
    );
    Ok(())
}
