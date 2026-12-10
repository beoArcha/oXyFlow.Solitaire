//! Running the built program as a child process and reading what it writes: the dev bridge over its
//! standard input, a `--dev-script` run over its output folder, and the images of both.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

pub(crate) const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

pub(crate) const SHORT: [&str; 8] = [
    r#"{"cmd":"start","game":"menu"}"#,
    r#"{"cmd":"snapshot","name":"menu"}"#,
    r#"{"cmd":"start","game":"klondike","seed":12345}"#,
    r#"{"cmd":"key","key":"o"}"#,
    r#"{"cmd":"snapshot","name":"quick"}"#,
    r#"{"cmd":"tick","ms":1200}"#,
    r#"{"cmd":"snapshot"}"#,
    r#"{"cmd":"quit"}"#,
];

pub(crate) fn oxysol(args: &[String]) -> Result<Output, String> {
    Command::new(env!("CARGO_BIN_EXE_oxysol"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|err| format!("spawn oxysol: {err}"))
}

/// Runs the program with `lines` on its standard input, one line each, and returns its output.
pub(crate) fn run_with_input(args: &[&str], lines: &[&str]) -> Result<Output, String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_oxysol"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("spawn oxysol: {err}"))?;
    let mut stdin = child.stdin.take().ok_or("stdin not piped")?;
    for line in lines {
        writeln!(stdin, "{line}").map_err(|err| format!("write stdin: {err}"))?;
    }
    drop(stdin);
    child
        .wait_with_output()
        .map_err(|err| format!("wait child: {err}"))
}

/// The dev bridge run over `lines`: its exit code, its raw output and one parsed response per line.
/// Its stderr must be empty; a bridge that logs an unexpected line fails the test here.
pub(crate) fn bridge(args: &[&str], lines: &[&str]) -> Result<(i32, Vec<u8>, Vec<Value>), String> {
    let output = run_with_input(args, lines)?;
    let stderr = stderr_of(&output);
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    let stdout =
        String::from_utf8(output.stdout.clone()).map_err(|err| format!("utf8 stdout: {err}"))?;
    let parsed = stdout
        .lines()
        .map(|line| {
            serde_json::from_str::<Value>(line)
                .map_err(|err| format!("invalid JSON line {line:?}: {err}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((output.status.code().unwrap_or(-1), output.stdout, parsed))
}

pub(crate) fn bridge_responses(args: &[&str], lines: &[&str]) -> Result<(i32, Vec<Value>), String> {
    let (code, _, parsed) = bridge(args, lines)?;
    Ok((code, parsed))
}

/// The dev bridge run over JSON commands, written to its standard input one line each.
pub(crate) fn bridge_values(args: &[&str], values: &[Value]) -> Result<(i32, Vec<Value>), String> {
    let lines: Vec<String> = values.iter().map(Value::to_string).collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    bridge_responses(args, &lines)
}

pub(crate) fn path_arg(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

pub(crate) fn write_scenario(dir: &Path, name: &str, lines: &[&str]) -> Result<PathBuf, String> {
    let path = dir.join(name);
    fs::write(&path, lines.join("\n")).map_err(|err| format!("write scenario: {err}"))?;
    Ok(path)
}

pub(crate) fn run_script(scenario: &Path, out: &Path, extra: &[&str]) -> Result<Output, String> {
    let mut args = vec![
        "--dev-script".to_owned(),
        path_arg(scenario),
        "--dev-out".to_owned(),
        path_arg(out),
    ];
    args.extend(extra.iter().map(|arg| (*arg).to_owned()));
    oxysol(&args)
}

pub(crate) fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub(crate) fn read_text(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|err| format!("read {}: {err}", path.display()))
}

pub(crate) fn read_json(path: &Path) -> Result<Value, String> {
    let text = read_text(path)?;
    serde_json::from_str(&text).map_err(|err| format!("parse {}: {err}", path.display()))
}

pub(crate) fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|err| format!("read {}: {err}", path.display()))
}

pub(crate) fn png_size(bytes: &[u8]) -> (u64, u64) {
    let word =
        |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    (u64::from(word(16)), u64::from(word(20)))
}

pub(crate) fn frame_files(out: &Path) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(out.join("frames")).map_err(|err| format!("frames: {err}"))? {
        let entry = entry.map_err(|err| format!("frames entry: {err}"))?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}
