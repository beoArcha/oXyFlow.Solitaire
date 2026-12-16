//! The layout warnings of a command that steps several frames (O-165): a script reads the same
//! findings whether it presses the keys itself or reaches the screen with one command. The
//! permanent trigger is the main menu language tooltip cleared by a key (`warning_trigger`).

use super::support::program::{bridge_responses, read_json, run_script, stderr_of, write_scenario};

/// The chosen permanent layout-warning trigger for the bridge tests: start the main menu, hover
/// the language selector at cell (2, 1), then press `Down`. Frame 2 draws the language tooltip
/// hovered after the pointer was cleared (`STICKY_HOVER_AFTER_KEY`).
pub(super) fn warning_trigger() -> Vec<&'static str> {
    vec![
        r#"{"cmd":"start","game":"menu","include_state":false}"#,
        r#"{"cmd":"mouse","action":"move","x":2,"y":1,"include_state":false}"#,
        r#"{"cmd":"key","key":"Down","include_state":false}"#,
    ]
}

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

#[test]
fn a_command_reports_the_findings_of_every_frame_it_drew_once() -> Result<(), String> {
    let mut script = warning_trigger();
    script.push(r#"{"cmd":"action","id":"settings","include_state":false}"#);
    script.push(r#"{"cmd":"quit"}"#);
    let (code, responses) = bridge_responses(&["--dev-bridge"], &script)?;
    assert_eq!(code, 0);
    assert!(responses.iter().all(|response| response["ok"] == true));

    let acted = &responses[3];
    assert_eq!(
        warning_codes(acted),
        ["STICKY_HOVER_AFTER_KEY"],
        "the action's key frames all draw the tooltip hovered with no active pointer hover, \
         and the finding is reported once"
    );
    assert_eq!(
        acted["warnings"][0]["frame_id"],
        responses[2]["frame_id"]
            .as_u64()
            .map_or(0, |frame| frame + 1),
        "it is the first frame of the command, not the last one: {acted}"
    );
    assert_eq!(
        acted["warnings"][0]["message"],
        "Tooltip `language_tooltip` still drawn hovered without active pointer hover"
    );
    Ok(())
}

#[test]
fn a_script_records_the_findings_of_every_frame_of_a_command() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let mut lines = warning_trigger();
    lines.push(r#"{"cmd":"action","id":"settings","include_state":false}"#);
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
        .filter(|warning| warning["code"] == "STICKY_HOVER_AFTER_KEY")
        .filter_map(|warning| warning["frame_id"].as_u64())
        .collect();
    assert_eq!(
        frames,
        [2, 3],
        "the pointer-clearing key and the first frame of the action: {warnings:?}"
    );
    Ok(())
}
