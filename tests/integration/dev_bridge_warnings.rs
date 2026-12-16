//! The layout warnings of a command (O-165): a script reads the same findings as the stdin bridge.
//! The permanent trigger is the test-only synthetic hover frame (`warning_trigger`), because no
//! real frame of the game has a finding that is not a bug.

use super::support::program::{bridge_responses, read_json, run_script, stderr_of, write_scenario};

/// The chosen permanent layout-warning trigger for the bridge tests: start the menu, then record
/// three test-only synthetic frames with a hovered footer and no active pointer
/// (`STICKY_HOVER_AFTER_KEY`, frames 1 and 2, the first finding repeated on frame 3).
pub(super) fn warning_trigger() -> Vec<&'static str> {
    vec![
        r#"{"cmd":"start","game":"menu","include_state":false}"#,
        r#"{"cmd":"synthetic_trace","frames":3}"#,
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
fn a_command_reports_the_finding_of_the_synthetic_trace_frame() -> Result<(), String> {
    let mut script = warning_trigger();
    script.push(r#"{"cmd":"quit"}"#);
    let (code, responses) = bridge_responses(&["--dev-bridge"], &script)?;
    assert_eq!(code, 0);
    assert!(responses.iter().all(|response| response["ok"] == true));

    let acted = &responses[1];
    assert_eq!(
        acted["frame_id"],
        responses[0]["frame_id"]
            .as_u64()
            .map_or(0, |frame| frame + 3),
        "the command drew three frames: {acted}"
    );
    assert_eq!(
        warning_codes(acted),
        ["STICKY_HOVER_AFTER_KEY", "STICKY_HOVER_AFTER_KEY"],
        "the three synthetic frames draw two distinct findings, the repeated one reported once"
    );
    let frames: Vec<u64> = acted["warnings"]
        .as_array()
        .ok_or("missing warnings on the synthetic trace")?
        .iter()
        .filter_map(|warning| warning["frame_id"].as_u64())
        .collect();
    assert_eq!(
        frames,
        [1, 2],
        "each finding is reported at the first frame it appeared: {acted}"
    );
    assert_eq!(
        acted["warnings"][0]["message"],
        "Footer `synthetic_footer` still drawn hovered without active pointer hover"
    );
    assert_eq!(
        acted["warnings"][1]["message"],
        "Footer `synthetic_footer_alt` still drawn hovered without active pointer hover"
    );
    Ok(())
}

#[test]
fn a_script_records_the_findings_of_the_synthetic_trace_frames() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let mut lines = warning_trigger();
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
    assert_eq!(frames, [1, 2], "the synthetic trace frames: {warnings:?}");
    Ok(())
}
