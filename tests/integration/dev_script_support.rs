//! Helpers shared by the `--dev-script` integration tests: running the program, writing scenario
//! files and reading the output folder.

use std::fs;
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
