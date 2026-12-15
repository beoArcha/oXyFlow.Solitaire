//! The layout warnings of a command that steps several frames (O-165): a script reads the same
//! findings whether it presses the keys itself or reaches the screen with one command. The
//! permanent trigger is the board with its moves panel focused (O-184); it needs a new one
//! when the board pane stops showing primary focus beside the panel.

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

const MOVES_PANEL: [&str; 8] = [
    r#"{"cmd":"start","game":"klondike","seed":12345,"cols":200,"rows":60,"include_state":false}"#,
    r#"{"cmd":"key","key":"Right","include_state":false}"#,
    r#"{"cmd":"key","key":"Right","include_state":false}"#,
    r#"{"cmd":"key","key":"Right","include_state":false}"#,
    r#"{"cmd":"key","key":"Right","include_state":false}"#,
    r#"{"cmd":"key","key":"Right","include_state":false}"#,
    r#"{"cmd":"key","key":"Right","include_state":false}"#,
    r#"{"cmd":"key","key":"Tab","include_state":false}"#,
];

#[test]
fn a_command_reports_the_findings_of_every_frame_it_drew_once() -> Result<(), String> {
    let mut script = MOVES_PANEL.to_vec();
    script.push(r#"{"cmd":"mouse","action":"right_click","x":170,"y":37,"include_state":false}"#);
    script.push(r#"{"cmd":"quit"}"#);
    let (code, responses) = bridge_responses(&["--dev-bridge"], &script)?;
    assert_eq!(code, 0);
    assert!(responses.iter().all(|response| response["ok"] == true));

    let clicked = &responses[8];
    assert_eq!(
        warning_codes(clicked),
        ["DUAL_ACTIVE_FOCUS"],
        "the two frames of the right click all show the board and the moves panel with primary focus, \
         and the finding is reported once"
    );
    assert_eq!(
        clicked["warnings"][0]["frame_id"],
        responses[7]["frame_id"]
            .as_u64()
            .map_or(0, |frame| frame + 1),
        "it is the first frame of the command, not the last one: {clicked}"
    );
    Ok(())
}

#[test]
fn a_script_records_the_findings_of_every_frame_of_a_command() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let mut lines = MOVES_PANEL.to_vec();
    lines.push(r#"{"cmd":"mouse","action":"right_click","x":170,"y":37}"#);
    lines.push(r#"{"cmd":"quit"}"#);
    let scenario = write_scenario(dir.path(), "warnings.jsonl", &lines)?;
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
        [7, 8],
        "the focus key and the first frame of the click: {warnings:?}"
    );
    Ok(())
}
