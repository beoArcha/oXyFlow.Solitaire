use serde_json::{Value, json};

use super::{McpSession, call, structured_of};

fn screen_text(resp: &Value) -> Result<String, String> {
    resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or_else(|| "get_screen must return the text frame as text content".to_owned())
        .map(str::to_owned)
}

fn get_screen(mcp: &mut McpSession, id: u64) -> Result<(String, Value), String> {
    let resp = call(mcp, id, "get_screen", json!({}))?;
    let text = screen_text(&resp)?;
    let structured = structured_of(&resp)?;
    assert!(
        structured.get("text_frame").is_none(),
        "the text frame must not be in the structured result twice: {structured}"
    );
    assert!(structured["state"].is_object(), "state: {structured}");
    assert!(structured["warnings"].is_array(), "warnings: {structured}");
    Ok((text, structured))
}

#[test]
fn dev_mcp_get_screen_repeats_the_step_text_and_follows_a_quiet_step() -> Result<(), String> {
    let mut mcp = McpSession::spawn(&["--dev-mcp"])?;
    mcp.request(
        1,
        "initialize",
        Some(json!({
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "oxysol-integration-test", "version": "0.1.0" }
        })),
    )?;
    mcp.send(&json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    }))?;

    let refused = mcp.request(
        2,
        "tools/call",
        Some(json!({ "name": "get_screen", "arguments": {} })),
    )?;
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    let refused_error = structured_of(&refused)?;
    assert!(
        refused_error["error"]
            .as_str()
            .unwrap_or_default()
            .contains("no session started"),
        "before new_game the bridge error must come through: {refused_error}"
    );

    let started = call(
        &mut mcp,
        3,
        "new_game",
        json!({ "cols": 120, "rows": 40, "game": "klondike", "seed": 12345 }),
    )?;
    assert_eq!(structured_of(&started)?["ok"], true);

    let stepped = call(
        &mut mcp,
        4,
        "step",
        json!({ "actions": [{ "kind": "key", "key": "s" }], "include_text": true }),
    )?;
    let stepped = structured_of(&stepped)?;
    let step_text = stepped["text_frame"]
        .as_str()
        .ok_or("step with include_text must return a text frame")?
        .to_owned();
    let step_frame = stepped["frame_id"].clone();

    let (first_text, first) = get_screen(&mut mcp, 5)?;
    assert_eq!(first_text, step_text);
    assert_eq!(first["frame_id"], step_frame);
    let (second_text, second) = get_screen(&mut mcp, 6)?;
    assert_eq!(second_text, step_text);
    assert_eq!(second["frame_id"], step_frame);

    let quiet = call(
        &mut mcp,
        7,
        "step",
        json!({ "actions": [{ "kind": "key", "key": "s" }] }),
    )?;
    let quiet = structured_of(&quiet)?;
    assert_eq!(quiet["ok"], true, "{quiet}");
    assert!(
        matches!(quiet.get("text_frame"), None | Some(Value::Null)),
        "a step without include_text carries no text frame: {quiet}"
    );

    let (changed_text, changed) = get_screen(&mut mcp, 8)?;
    assert!(
        !changed_text.is_empty(),
        "get_screen must give the changed screen"
    );
    assert_ne!(
        changed_text, step_text,
        "the screen changed by the quiet step"
    );
    assert_eq!(changed["frame_id"], quiet["frame_id"]);

    let quit = call(&mut mcp, 9, "quit", json!({}))?;
    assert_eq!(structured_of(&quit)?["ok"], true);
    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    Ok(())
}
