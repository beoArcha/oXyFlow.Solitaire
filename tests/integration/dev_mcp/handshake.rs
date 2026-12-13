//! The handshake of the MCP server: the tools it lists, a first game and a clean quit.

use serde_json::{Value, json};

use super::McpSession;

#[test]
fn dev_mcp_handshake_new_game_and_quit_exits_cleanly() -> Result<(), String> {
    let mut mcp = McpSession::spawn(&["--dev-mcp"])?;

    let init = mcp.request(
        1,
        "initialize",
        Some(json!({
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "oxysol-integration-test", "version": "0.1.0" }
        })),
    )?;
    assert_eq!(init["result"]["serverInfo"]["name"], "oxysol-mcp");
    assert!(init["result"]["capabilities"]["tools"].is_object());

    mcp.send(&json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    }))?;

    let tools_resp = mcp.request(2, "tools/list", None)?;
    let tools = tools_resp["result"]["tools"]
        .as_array()
        .ok_or("tools/list did not return tools array")?;
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    assert_eq!(
        names,
        vec![
            "capture_screenshot",
            "get_logs",
            "get_screen",
            "get_state",
            "new_game",
            "quit",
            "step"
        ]
    );
    let description_of = |name: &str| {
        tools
            .iter()
            .find(|tool| tool["name"] == name)
            .and_then(|tool| tool["description"].as_str())
            .unwrap_or_default()
            .to_owned()
    };
    assert!(
        description_of("step").contains("32"),
        "step description must state the 32-action limit: {}",
        description_of("step")
    );
    assert!(
        description_of("get_logs").contains("200"),
        "get_logs description must state the 200-entry ring buffer: {}",
        description_of("get_logs")
    );
    let get_state_desc = description_of("get_state");
    assert!(
        get_state_desc.contains("player") && get_state_desc.contains("default"),
        "get_state description must state the player default: {get_state_desc}"
    );
    assert!(
        get_state_desc.contains("legal_moves") && get_state_desc.contains("play action"),
        "get_state description must say that step plays a legal move code: {get_state_desc}"
    );
    assert!(
        !get_state_desc.contains("no step action plays a code"),
        "get_state description must not deny the play action: {get_state_desc}"
    );
    let step_desc = description_of("step");
    assert!(
        step_desc.contains("play") && step_desc.contains("legal_moves"),
        "step description must name the play action and where its code comes from: {step_desc}"
    );
    assert!(
        step_desc.contains("position it was listed for"),
        "step description must say a code holds for its position only: {step_desc}"
    );
    assert!(
        description_of("capture_screenshot").contains("without advancing"),
        "capture_screenshot description must say it does not advance a frame: {}",
        description_of("capture_screenshot")
    );
    assert!(
        description_of("quit").contains("exits"),
        "quit description must say the process exits: {}",
        description_of("quit")
    );

    let game_resp = mcp.request(
        3,
        "tools/call",
        Some(json!({
            "name": "new_game",
            "arguments": {
                "cols": 120,
                "rows": 40,
                "game": "klondike",
                "seed": 12345,
                "theme": "dark",
                "lang": "en-US",
                "ascii": false
            }
        })),
    )?;
    assert_ne!(game_resp["result"]["isError"], true, "{game_resp}");
    let content_text = game_resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("new_game result missing text content")?;
    let bridge_resp: Value = serde_json::from_str(content_text)
        .map_err(|err| format!("parse tool JSON content: {err}"))?;
    assert_eq!(bridge_resp["ok"], true);
    assert_eq!(bridge_resp["frame_id"], 0);
    assert_eq!(bridge_resp["state"]["screen"], "board");
    assert_eq!(bridge_resp["state"]["game_stats"]["seed"], 12345);
    assert_eq!(bridge_resp["state"]["game_stats"]["moves"], 0);
    assert!(
        bridge_resp["text_frame"]
            .as_str()
            .is_some_and(|frame| !frame.is_empty()),
        "new_game must return text_frame"
    );

    let quit_resp = mcp.request(
        4,
        "tools/call",
        Some(json!({
            "name": "quit",
            "arguments": {}
        })),
    )?;
    assert_ne!(quit_resp["result"]["isError"], true, "{quit_resp}");
    let quit_text = quit_resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("quit result missing text content")?;
    let quit_bridge: Value =
        serde_json::from_str(quit_text).map_err(|err| format!("parse quit JSON content: {err}"))?;
    assert_eq!(quit_bridge["ok"], true);
    let has_quit_event = quit_bridge["events"]
        .as_array()
        .is_some_and(|events| events.iter().any(|ev| ev["kind"] == "quit"));
    assert!(has_quit_event, "expected quit event: {quit_bridge}");

    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    Ok(())
}
