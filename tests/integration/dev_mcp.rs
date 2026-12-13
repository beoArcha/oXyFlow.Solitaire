use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use oxysol_core::Variant;
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;
use serde_json::{Value, json};

use super::support::program::{bridge_values, path_arg, stderr_of};

mod actions;
mod play;
mod screen;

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

fn find_cell(text: &str, needle: &str) -> Option<(u16, u16)> {
    text.lines().enumerate().find_map(|(row, line)| {
        let byte = line.find(needle)?;
        let col = line[..byte].chars().count();
        Some((u16::try_from(col).ok()?, u16::try_from(row).ok()?))
    })
}

fn card_needle(code: &str) -> String {
    let rank = if code.starts_with('T') {
        "10"
    } else {
        &code[..1]
    };
    let suit = match code.chars().nth(1) {
        Some('S') => "\u{2660}",
        Some('H') => "\u{2665}",
        Some('D') => "\u{2666}",
        _ => "\u{2663}",
    };
    format!("{rank}{suit}")
}

fn pile_cards(export: &Value, code: &str) -> Vec<String> {
    export["piles"]
        .as_array()
        .and_then(|piles| piles.iter().find(|pile| pile["code"] == code))
        .and_then(|pile| pile["cards"].as_array())
        .map(|cards| {
            cards
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn get_state_export(
    mcp: &mut McpSession,
    id: u64,
    arguments: Value,
) -> Result<(String, Value), String> {
    let resp = call(mcp, id, "get_state", arguments)?;
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("get_state must return the export as text content")?
        .to_owned();
    Ok((text, structured_of(&resp)?))
}

#[test]
fn dev_mcp_get_state_plays_a_transfer_move_by_clicking_its_cards() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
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
    let text_frame = started["text_frame"]
        .as_str()
        .ok_or("text frame missing")?
        .to_owned();

    let ticked = call(
        &mut mcp,
        3,
        "step",
        json!({ "actions": [{ "kind": "tick", "ms": 2000 }] }),
    )?;
    let ticked = structured_of(&ticked)?;
    assert_eq!(ticked["frame_id"], 1);

    let (export_text, state_view) = get_state_export(&mut mcp, 4, json!({}))?;
    assert_eq!(state_view["frame_id"], 1, "get_state advances no frame");
    assert_eq!(state_view["ok"], true);
    assert!(state_view["state"].is_object());
    assert!(state_view["warnings"].is_array());
    assert!(
        state_view.get("export").is_none(),
        "export is text content only: {state_view}"
    );
    let export: Value =
        serde_json::from_str(&export_text).map_err(|err| format!("parse: {err}"))?;
    assert_eq!(
        export["view"], "player",
        "the player view is the default: {export_text}"
    );
    assert!(
        export.get("seed").is_none(),
        "no seed in the player view: {export_text}"
    );
    assert!(
        export_text.contains("XX"),
        "hidden cards stay hidden: {export_text}"
    );
    assert_eq!(export["counters"]["elapsed_seconds"], 2);
    assert_eq!(export["counters"]["moves"], 0);
    let legal: Vec<String> = export["legal_moves"]
        .as_array()
        .ok_or("legal_moves missing")?
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    let chosen = legal
        .iter()
        .find(|mv| {
            let Some((from, to)) = mv.split_once('-') else {
                return false;
            };
            !mv.contains('x')
                && pile_cards(&export, from).last().is_some()
                && pile_cards(&export, to).last().is_some()
        })
        .ok_or("no transfer between two shown piles")?
        .clone();
    assert_eq!(chosen, "T3-T7", "the one transfer of this deal: {legal:?}");
    let (from, to) = chosen.split_once('-').ok_or("move code shape")?;
    let source_card = pile_cards(&export, from)
        .last()
        .ok_or("source empty")?
        .clone();
    let target_card = pile_cards(&export, to)
        .last()
        .ok_or("target empty")?
        .clone();
    let (sx, sy) = find_cell(&text_frame, &card_needle(&source_card))
        .ok_or("source card not in text frame")?;
    let (tx, ty) = find_cell(&text_frame, &card_needle(&target_card))
        .ok_or("target card not in text frame")?;

    let played = call(
        &mut mcp,
        5,
        "step",
        json!({ "actions": [
            { "kind": "mouse", "action": "click", "x": sx, "y": sy },
            { "kind": "mouse", "action": "click", "x": tx, "y": ty }
        ] }),
    )?;
    let played = structured_of(&played)?;
    assert_eq!(
        played["state"]["game_stats"]["moves"], 1,
        "the transfer was played: {played}"
    );

    let (after_text, after_view) = get_state_export(&mut mcp, 6, json!({}))?;
    let after: Value = serde_json::from_str(&after_text).map_err(|err| format!("parse: {err}"))?;
    assert_eq!(after["counters"]["moves"], 1);
    assert_eq!(after["counters"]["elapsed_seconds"], 2);
    assert!(
        !pile_cards(&after, from).contains(&source_card),
        "{chosen} left {from}"
    );
    assert_eq!(
        pile_cards(&after, to).last(),
        Some(&source_card),
        "{chosen} landed on {to}"
    );
    assert!(
        after["legal_moves"]
            .as_array()
            .is_some_and(|ms| !ms.iter().any(|m| m == &chosen))
    );

    let bridge_json = dir.path().join("expected.json");
    let (code, _) = bridge_values(
        &["--dev-bridge"],
        &[
            json!({"cmd": "start", "cols": 120, "rows": 40, "game": "klondike", "seed": 12345, "theme": "dark", "lang": "en-US", "ascii": false, "include_state": false}),
            json!({"cmd": "tick", "ms": 2000, "include_state": false}),
            json!({"cmd": "snapshot", "include_state": false, "include_text": false, "json_path": path_arg(&bridge_json), "view": "player"}),
        ],
    )?;
    assert_eq!(code, 0);
    let expected = std::fs::read_to_string(&bridge_json)
        .map_err(|err| format!("read bridge export: {err}"))?;
    assert_eq!(
        export_text, expected,
        "get_state gives the P8-37 bytes of the same session"
    );

    let (toml_text, toml_view) =
        get_state_export(&mut mcp, 7, json!({"view": "full", "format": "toml"}))?;
    assert_eq!(
        toml_view["frame_id"], after_view["frame_id"],
        "full view also advances no frame"
    );
    assert!(toml_text.contains("view = \"full\""), "{toml_text}");
    assert!(
        toml_text.contains("seed = \"12345\""),
        "full view only on request: {toml_text}"
    );

    let refused = mcp.request(
        8,
        "tools/call",
        Some(json!({ "name": "get_state", "arguments": { "view": "bogus" } })),
    )?;
    assert_eq!(refused["result"]["isError"], true, "{refused}");

    let quit = call(&mut mcp, 9, "quit", json!({}))?;
    assert_eq!(structured_of(&quit)?["ok"], true);
    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    Ok(())
}

fn expected_game_values() -> Vec<String> {
    let mut games = vec!["menu".to_owned()];
    games.extend(
        Variant::ALL
            .into_iter()
            .map(|variant| variant.spec().name.to_owned()),
    );
    games
}

fn expected_theme_values() -> Result<Vec<String>, String> {
    ThemeId::ALL
        .into_iter()
        .map(|theme| {
            serde_json::to_value(theme)
                .map_err(|err| format!("theme name: {err}"))?
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| "theme name is not a string".to_owned())
        })
        .collect()
}

fn expected_lang_values() -> Vec<String> {
    Locale::offered()
        .into_iter()
        .map(|locale| locale.id().to_owned())
        .collect()
}

fn enum_with_null(values: &[String]) -> Value {
    let mut members: Vec<Value> = values
        .iter()
        .map(|value| Value::String(value.clone()))
        .collect();
    members.push(Value::Null);
    Value::Array(members)
}

#[test]
fn dev_mcp_new_game_schema_lists_the_offered_names_and_each_one_starts() -> Result<(), String> {
    let games = expected_game_values();
    let themes = expected_theme_values()?;
    assert_eq!(themes.len(), ThemeId::ALL.len());
    let langs = expected_lang_values();
    let first_game = games[1].clone();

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

    let tools_resp = mcp.request(2, "tools/list", None)?;
    let new_game_tool = tools_resp["result"]["tools"]
        .as_array()
        .ok_or("tools/list did not return tools array")?
        .iter()
        .find(|tool| tool["name"] == "new_game")
        .ok_or("tools/list has no new_game tool")?
        .clone();
    let properties = &new_game_tool["inputSchema"]["properties"];
    for (field, expected) in [("game", &games), ("theme", &themes), ("lang", &langs)] {
        assert_eq!(
            properties[field]["enum"],
            enum_with_null(expected),
            "the {field} enum must be the offered names plus null: {new_game_tool}"
        );
        assert_eq!(properties[field]["type"], json!(["string", "null"]));
    }

    let mut next_id = 3_u64;
    let mut start = |mcp: &mut McpSession, arguments: Value| -> Result<Value, String> {
        let id = next_id;
        next_id += 1;
        let resp = call(mcp, id, "new_game", arguments)?;
        Ok(structured_of(&resp)?)
    };
    for game in &games {
        let started = start(&mut mcp, json!({ "game": game, "seed": 12345 }))?;
        assert_eq!(
            started["ok"], true,
            "offered game {game} must start: {started}"
        );
    }
    for theme in &themes {
        let started = start(
            &mut mcp,
            json!({ "game": first_game, "theme": theme, "seed": 12345 }),
        )?;
        assert_eq!(
            started["ok"], true,
            "offered theme {theme} must start: {started}"
        );
    }
    for lang in &langs {
        let started = start(
            &mut mcp,
            json!({ "game": first_game, "lang": lang, "seed": 12345 }),
        )?;
        assert_eq!(
            started["ok"], true,
            "offered language {lang} must start: {started}"
        );
    }

    for (arguments, expected_error) in [
        (
            json!({ "game": "nope-game" }),
            format!(
                "unknown game `nope-game`; valid games are: {}",
                games.join(", ")
            ),
        ),
        (
            json!({ "theme": "nope-theme" }),
            format!(
                "unknown theme `nope-theme`; valid themes are: {}",
                themes.join(", ")
            ),
        ),
        (
            json!({ "lang": "nope-lang" }),
            format!(
                "unknown language `nope-lang`; valid languages are: {}",
                langs.join(", ")
            ),
        ),
    ] {
        let id = next_id;
        next_id += 1;
        let resp = mcp.request(
            id,
            "tools/call",
            Some(json!({ "name": "new_game", "arguments": arguments })),
        )?;
        assert_eq!(resp["result"]["isError"], true, "{resp}");
        assert_eq!(
            structured_of(&resp)?["error"],
            Value::String(expected_error)
        );
    }

    let quit_id = next_id;
    let quit = call(&mut mcp, quit_id, "quit", json!({}))?;
    assert_eq!(structured_of(&quit)?["ok"], true);
    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    Ok(())
}
