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
    stdin: ChildStdin,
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
            stdin,
            stdout,
        })
    }

    fn send(&mut self, msg: &Value) -> Result<(), String> {
        writeln!(self.stdin, "{msg}").map_err(|err| format!("write stdin: {err}"))?;
        self.stdin
            .flush()
            .map_err(|err| format!("flush stdin: {err}"))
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

    fn wait_exit_before_eof(mut self) -> Result<(ExitStatus, String), String> {
        let deadline = Instant::now() + EXIT_TIMEOUT;
        loop {
            if let Some(status) = self
                .child
                .try_wait()
                .map_err(|err| format!("try_wait: {err}"))?
            {
                drop(self.stdin);
                let output = self
                    .child
                    .wait_with_output()
                    .map_err(|err| format!("collect output: {err}"))?;
                return Ok((status, stderr_of(&output)));
            }
            if Instant::now() >= deadline {
                if let Err(err) = self.child.kill() {
                    return Err(format!(
                        "oxysol --dev-mcp did not exit after quit (kill failed: {err})"
                    ));
                }
                return Err("oxysol --dev-mcp did not exit after quit".to_owned());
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
    assert_eq!(names, vec!["new_game", "quit"]);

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
