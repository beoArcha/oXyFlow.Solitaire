//! The `action` command of the dev bridge: a menu entry or a settings tab opened by its id (O-165).

use super::support::program::{
    bridge_responses, frame_files, read_json, run_script, stderr_of, write_scenario,
};

fn has_event(response: &serde_json::Value, kind: &str) -> bool {
    response["events"]
        .as_array()
        .is_some_and(|events| events.iter().any(|ev| ev["kind"] == kind))
}

#[test]
fn the_state_lists_the_actions_of_a_screen_and_resume_waits_for_a_saved_game() -> Result<(), String>
{
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"action","id":"settings"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);

    let menu = &responses[0]["state"]["actions"];
    let actions = menu.as_array().ok_or("the menu lists no actions")?;
    assert_eq!(actions.len(), 9, "{menu}");
    assert_eq!(actions[0]["id"], "resume");
    assert_eq!(actions[0]["available"], false);
    assert!(actions[0]["label"].is_string());
    assert_eq!(actions[5]["id"], "settings");
    assert_eq!(actions[5]["available"], true);

    let settings = &responses[1]["state"]["actions"];
    let tabs = settings.as_array().ok_or("the settings list no tabs")?;
    let ids: Vec<&str> = tabs.iter().filter_map(|tab| tab["id"].as_str()).collect();
    assert_eq!(
        ids,
        [
            "display", "cards", "sound", "popular", "gameplay", "rules", "seasons", "system"
        ]
    );
    Ok(())
}

#[test]
fn an_action_opens_a_menu_entry_and_a_settings_tab_by_id() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"action","id":"settings","include_text":true}"#,
            r#"{"cmd":"action","id":"sound"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert!(responses.iter().all(|response| response["ok"] == true));

    let opened = &responses[1];
    assert_eq!(opened["state"]["screen"], "settings");
    assert_eq!(opened["state"]["mode"], "popular");
    assert_eq!(opened["frame_id"], 5, "four Downs and Enter");
    assert!(has_event(opened, "screen_changed"));
    assert!(
        opened["text_frame"]
            .as_str()
            .is_some_and(|text| text.contains("Popular")),
        "the frame is the settings screen: {opened}"
    );

    let tabbed = &responses[2];
    assert_eq!(tabbed["state"]["mode"], "sound");
    assert_eq!(
        tabbed["frame_id"], 12,
        "the tab is seven Tabs forward, wrapping at the last"
    );
    Ok(())
}

#[test]
fn an_unknown_action_fails_and_names_the_ids_of_the_screen() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"action","id":"stat"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    let refused = &responses[1];
    assert_eq!(refused["ok"], false);
    assert_eq!(refused["frame_id"], 0, "nothing was pressed");
    let error = refused["error"].as_str().unwrap_or_default();
    assert!(
        error.contains("unknown action `stat` on the main menu"),
        "{error}"
    );
    assert!(error.contains("settings"), "{error}");
    assert!(error.contains("quit"), "{error}");
    Ok(())
}

#[test]
fn an_action_that_is_not_offered_now_says_so_in_its_own_words() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"action","id":"resume"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[1]["ok"], false);
    assert_eq!(
        responses[1]["error"],
        "action `resume` is not available on the main menu now"
    );
    Ok(())
}

#[test]
fn a_script_runs_an_action_and_refuses_a_capture_on_it() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "action.jsonl",
        &[
            r#"{"cmd":"start","game":"menu"}"#,
            r#"{"cmd":"action","id":"settings"}"#,
            r#"{"cmd":"snapshot","name":"settings"}"#,
            r#"{"cmd":"action","id":"sound","capture":{"png_path":"sound.png"}}"#,
            r#"{"cmd":"snapshot","name":"sound"}"#,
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
    assert_eq!(errors[0]["cmd"], "action");
    let message = errors[0]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("`capture` is not allowed in a script"),
        "{message}"
    );
    assert_eq!(
        frame_files(&out)?,
        [
            "0001-settings.png",
            "0001-settings.svg",
            "0002-sound.png",
            "0002-sound.svg"
        ],
        "the run goes on and the action without a capture still opened the tab"
    );
    Ok(())
}
