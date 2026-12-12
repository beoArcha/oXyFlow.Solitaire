//! The `action` step of the MCP `step` tool: a menu entry or a settings tab opened by its id (O-165).

use serde_json::{Value, json};

use super::{McpSession, call, structured_of};

#[test]
fn dev_mcp_step_opens_a_menu_entry_and_a_settings_tab_by_id() -> Result<(), String> {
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

    let menu = structured_of(&call(&mut mcp, 2, "new_game", json!({ "game": "menu" }))?)?;
    assert_eq!(menu["ok"], true);
    assert_eq!(menu["state"]["screen"], "main_menu");
    assert_eq!(menu["state"]["actions"][0]["id"], "resume");
    assert_eq!(menu["state"]["actions"][0]["available"], false);

    let opened = structured_of(&call(
        &mut mcp,
        3,
        "step",
        json!({ "actions": [{ "kind": "action", "id": "settings" }] }),
    )?)?;
    assert_eq!(opened["ok"], true);
    assert_eq!(opened["state"]["screen"], "settings");
    assert_eq!(opened["state"]["mode"], "popular");

    let tabbed = structured_of(&call(
        &mut mcp,
        4,
        "step",
        json!({ "actions": [{ "kind": "action", "id": "sound" }] }),
    )?)?;
    assert_eq!(tabbed["ok"], true);
    assert_eq!(tabbed["state"]["mode"], "sound");

    let refused = mcp.request(
        5,
        "tools/call",
        Some(json!({
            "name": "step",
            "arguments": { "actions": [{ "kind": "action", "id": "history" }] }
        })),
    )?;
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    let text: &str = refused["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("unknown action `history`"), "{text}");
    assert!(
        text.contains("popular, cards, screen, sound, gameplay"),
        "{text}"
    );

    let quit: Value = structured_of(&call(&mut mcp, 6, "quit", json!({}))?)?;
    assert_eq!(quit["ok"], true);
    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    Ok(())
}
