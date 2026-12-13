//! A screenshot is written under a private folder that every ending removes, also the end of input.

use serde_json::json;

use super::{McpSession, call, screenshot_folder_of, structured_of};

#[test]
fn dev_mcp_eof_after_capture_exits_and_removes_screenshot_folder() -> Result<(), String> {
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
        json!({ "cols": 120, "rows": 40, "game": "klondike", "seed": 12345 }),
    )?;
    assert_eq!(structured_of(&started)?["ok"], true);

    let shot = call(
        &mut mcp,
        3,
        "capture_screenshot",
        json!({ "format": "png" }),
    )?;
    let shot = structured_of(&shot)?;
    let png_path = shot["images"][0]["path"]
        .as_str()
        .ok_or("capture_screenshot must report the PNG file path")?
        .to_owned();
    let folder = screenshot_folder_of(&png_path)?;
    assert!(
        folder.exists(),
        "screenshot folder must exist while running: {}",
        folder.display()
    );

    let (status, stderr) = mcp.wait_exit_after_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    assert!(
        !folder.exists(),
        "screenshot folder must be removed after end of input: {}",
        folder.display()
    );
    Ok(())
}
