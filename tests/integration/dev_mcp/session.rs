//! One full MCP session: a game, keys, a click, a resize, a tick, a screenshot, the logs and a quit.

use serde_json::json;

use super::{McpSession, call, decode_base64, screenshot_folder_of, structured_of};

#[test]
fn dev_mcp_full_session_steps_screenshot_logs_and_quit() -> Result<(), String> {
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

    let started = call(
        &mut mcp,
        2,
        "new_game",
        json!({ "cols": 120, "rows": 40, "game": "klondike", "seed": 12345, "theme": "dark", "lang": "en-US", "ascii": false }),
    )?;
    let started = structured_of(&started)?;
    assert_eq!(started["ok"], true);
    assert_eq!(started["state"]["screen"], "board");
    assert!(
        started["warnings"].is_array(),
        "warnings must be present: {started}"
    );

    let keyed = call(
        &mut mcp,
        3,
        "step",
        json!({ "actions": [{ "kind": "key", "key": "s" }], "include_text": true }),
    )?;
    let keyed = structured_of(&keyed)?;
    assert_eq!(keyed["ok"], true);
    assert_eq!(keyed["frame_id"], 1);
    assert!(keyed["text_frame"].as_str().is_some_and(|f| !f.is_empty()));

    let clicked = call(
        &mut mcp,
        4,
        "step",
        json!({ "actions": [{ "kind": "mouse", "action": "click", "x": 10, "y": 10 }] }),
    )?;
    let clicked = structured_of(&clicked)?;
    assert_eq!(clicked["ok"], true);
    assert!(
        clicked["state"].is_object(),
        "step must return latest state: {clicked}"
    );

    let batched = call(
        &mut mcp,
        5,
        "step",
        json!({ "actions": [
            { "kind": "resize", "cols": 100, "rows": 30 },
            { "kind": "tick", "ms": 100 }
        ] }),
    )?;
    let batched = structured_of(&batched)?;
    assert_eq!(batched["ok"], true);
    assert!(batched["warnings"].is_array());

    let shot = call(
        &mut mcp,
        6,
        "capture_screenshot",
        json!({ "format": "png" }),
    )?;
    let shot_structured = structured_of(&shot)?;
    assert_eq!(shot_structured["ok"], true);
    assert!(shot_structured["state"].is_object());
    assert!(shot_structured["warnings"].is_array());
    let png_path = shot_structured["images"][0]["path"]
        .as_str()
        .ok_or("capture_screenshot must report the PNG file path")?
        .to_owned();
    assert_eq!(shot_structured["images"][0]["format"], "png");
    assert!(
        std::path::Path::new(&png_path).is_file(),
        "PNG file missing: {png_path}"
    );
    let image = shot["result"]["content"]
        .as_array()
        .and_then(|content| content.iter().find(|b| b["type"] == "image"))
        .ok_or("capture_screenshot must return an image content block")?;
    assert_eq!(image["mimeType"], "image/png");
    let png = decode_base64(image["data"].as_str().ok_or("image data missing")?);
    assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10], "PNG header");

    let logs = call(&mut mcp, 7, "get_logs", json!({ "tail": 50 }))?;
    let logs = structured_of(&logs)?;
    let entries = logs["logs"].as_array().ok_or("get_logs must return logs")?;
    assert!(
        entries.len() >= 5,
        "expected at least the calls so far: {logs}"
    );
    for entry in entries {
        assert!(entry.get("frame_id").is_some(), "log entry: {entry}");
        assert!(entry["events"].is_array() && entry["warnings"].is_array());
    }

    let warnings = call(
        &mut mcp,
        8,
        "get_logs",
        json!({ "tail": 50, "warnings_only": true }),
    )?;
    let warnings = structured_of(&warnings)?;
    for entry in warnings["logs"].as_array().unwrap_or(&Vec::new()) {
        assert!(
            entry["warnings"].as_array().is_some_and(|w| !w.is_empty()),
            "warnings_only entry must carry warnings: {entry}"
        );
    }

    let quit = call(&mut mcp, 9, "quit", json!({}))?;
    let quit = structured_of(&quit)?;
    assert_eq!(quit["ok"], true);

    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    let folder = screenshot_folder_of(&png_path)?;
    assert!(
        !folder.exists(),
        "screenshot folder must be removed after quit: {}",
        folder.display()
    );
    Ok(())
}
