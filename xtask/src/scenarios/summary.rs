//! Extracts Cargo artifact paths and `--dev-script` manifest summaries from parsed JSON.

use std::path::PathBuf;

use super::json::{JsonError, Value, parse};

pub enum CargoLine {
    Executable(PathBuf),
    Message(String),
}

/// Extracts either the compiled `oxysol` binary path or a rendered compiler message from one line
/// of `cargo build --message-format=json`.
pub fn extract_cargo_line(line: &str) -> Option<CargoLine> {
    let value = parse(line).ok()?;
    match value.get("reason")?.as_str()? {
        "compiler-artifact" => extract_executable(&value),
        "compiler-message" => value
            .get("message")?
            .get("rendered")?
            .as_str()
            .map(|text| CargoLine::Message(text.to_owned())),
        _ => None,
    }
}

fn extract_executable(value: &Value) -> Option<CargoLine> {
    let target = value.get("target")?;
    if target.get("name")?.as_str()? != "oxysol" {
        return None;
    }
    let is_bin = target
        .get("kind")?
        .as_array()?
        .iter()
        .any(|kind| kind.as_str() == Some("bin"));
    if !is_bin {
        return None;
    }
    let path = value.get("executable")?.as_str()?;
    (!path.is_empty()).then(|| CargoLine::Executable(PathBuf::from(path)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestSummary {
    pub frames: usize,
    pub errors: usize,
    pub first_error: Option<String>,
}

/// Summarizes the frame count, error count, and first error message from `manifest.json`.
pub fn parse_manifest(text: &str) -> Result<ManifestSummary, JsonError> {
    let root = parse(text)?;
    let frames = root
        .get("frames")
        .and_then(Value::as_array)
        .map_or(0, <[_]>::len);
    let errors = root.get("errors").and_then(Value::as_array).unwrap_or(&[]);
    let first_error = errors.first().map(format_manifest_error);
    Ok(ManifestSummary {
        frames,
        errors: errors.len(),
        first_error,
    })
}

fn format_manifest_error(entry: &Value) -> String {
    let line = entry
        .get("line")
        .and_then(Value::as_u64)
        .map_or_else(|| "?".to_owned(), |n| n.to_string());
    let cmd = entry
        .get("cmd")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let message = entry
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("command failed");
    format!("line {line} ({cmd}): {message}")
}
