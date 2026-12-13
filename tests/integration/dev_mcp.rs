//! The MCP server of the game: the client that speaks to it and the helpers its tests share.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::support::program::stderr_of;

mod actions;
mod capture;
mod handshake;
mod options;
mod play;
mod schema;
mod screen;
mod session;
mod state;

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
