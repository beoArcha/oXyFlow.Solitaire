use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::support::program::stderr_of;

const EXIT_TIMEOUT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(20);

struct McpSession {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl McpSession {
    fn spawn(args: &[&str]) -> Result<Self, String> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_oxysol"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err| format!("spawn oxysol --dev-mcp: {err}"))?;
        let stdin = child.stdin.take().ok_or("stdin not piped")?;
        let stdout = BufReader::new(child.stdout.take().ok_or("stdout not piped")?);
        Ok(Self {
            child,
            stdin: Some(stdin),
            stdout,
        })
    }

    fn send(&mut self, msg: &Value) -> Result<(), String> {
        let stdin = self.stdin.as_mut().ok_or("stdin already closed")?;
        writeln!(stdin, "{msg}").map_err(|err| format!("write stdin: {err}"))?;
        stdin.flush().map_err(|err| format!("flush stdin: {err}"))
    }

    fn recv(&mut self) -> Result<Value, String> {
        let mut line = String::new();
        let read = self
            .stdout
            .read_line(&mut line)
            .map_err(|err| format!("read stdout: {err}"))?;
        if read == 0 {
            return Err("unexpected EOF from oxysol --dev-mcp".to_owned());
        }
        serde_json::from_str(&line).map_err(|err| format!("invalid JSON-RPC {line:?}: {err}"))
    }

    fn request(&mut self, id: u64, method: &str, params: Option<Value>) -> Result<Value, String> {
        let mut req = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
        });
        if let Some(params) = params {
            req["params"] = params;
        }
        self.send(&req)?;
        let resp = self.recv()?;
        assert_eq!(resp["id"], id, "unexpected response id: {resp}");
        Ok(resp)
    }

    fn wait_exit_before_eof(self) -> Result<(ExitStatus, String), String> {
        self.wait_exit("quit")
    }

    fn wait_exit_after_eof(mut self) -> Result<(ExitStatus, String), String> {
        drop(self.stdin.take());
        self.wait_exit("end of input")
    }

    fn wait_exit(mut self, reason: &str) -> Result<(ExitStatus, String), String> {
        let deadline = Instant::now() + EXIT_TIMEOUT;
        loop {
            if let Some(status) = self
                .child
                .try_wait()
                .map_err(|err| format!("try_wait: {err}"))?
            {
                drop(self.stdin.take());
                let output = self
                    .child
                    .wait_with_output()
                    .map_err(|err| format!("collect output: {err}"))?;
                return Ok((status, stderr_of(&output)));
            }
            if Instant::now() >= deadline {
                if let Err(err) = self.child.kill() {
                    return Err(format!(
                        "oxysol --dev-mcp did not exit after {reason} (kill failed: {err})"
                    ));
                }
                return Err(format!("oxysol --dev-mcp did not exit after {reason}"));
            }
            thread::sleep(POLL_INTERVAL);
        }
    }
}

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
        vec!["capture_screenshot", "get_logs", "new_game", "quit", "step"]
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

fn screenshot_folder_of(png_path: &str) -> Result<std::path::PathBuf, String> {
    std::path::Path::new(png_path)
        .parent()
        .map(std::path::Path::to_path_buf)
        .ok_or_else(|| format!("PNG path has no parent folder: {png_path}"))
}

fn structured_of(resp: &Value) -> Result<Value, String> {
    if let Some(structured) = resp["result"]["structuredContent"].as_object() {
        return Ok(Value::Object(structured.clone()));
    }
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("tool result missing structuredContent and text")?;
    serde_json::from_str(text).map_err(|err| format!("parse tool JSON content: {err}"))
}

fn call(mcp: &mut McpSession, id: u64, name: &str, args: Value) -> Result<Value, String> {
    let resp = mcp.request(
        id,
        "tools/call",
        Some(json!({ "name": name, "arguments": args })),
    )?;
    assert_ne!(resp["result"]["isError"], true, "{name} failed: {resp}");
    Ok(resp)
}

fn decode_base64(text: &str) -> Vec<u8> {
    fn value(byte: u8) -> u32 {
        match byte {
            b'A'..=b'Z' => u32::from(byte - b'A'),
            b'a'..=b'z' => u32::from(byte - b'a' + 26),
            b'0'..=b'9' => u32::from(byte - b'0' + 52),
            b'+' => 62,
            b'/' => 63,
            _ => 0,
        }
    }
    let bytes: Vec<u8> = text.bytes().filter(|b| *b != b'=').collect();
    let mut out = Vec::new();
    for chunk in bytes.chunks(4) {
        let mut acc: u32 = 0;
        for (index, byte) in chunk.iter().enumerate() {
            acc |= value(*byte) << (18 - 6 * index);
        }
        out.push((acc >> 16) as u8);
        if chunk.len() > 2 {
            out.push((acc >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(acc as u8);
        }
    }
    out
}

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
