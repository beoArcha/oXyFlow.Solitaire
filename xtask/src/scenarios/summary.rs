//! Extracts Cargo artifact paths and `--dev-script` manifest summaries with `serde_json`.

use std::path::PathBuf;

use serde::Deserialize;
use serde_json::Value;

pub enum CargoLine {
    Executable(PathBuf),
    Message(String),
}

pub fn extract_cargo_line(line: &str) -> Option<CargoLine> {
    let value: Value = serde_json::from_str(line).ok()?;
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

#[derive(Deserialize)]
struct RawManifest {
    frames: Vec<Value>,
    errors: Vec<RawError>,
}

#[derive(Deserialize)]
struct RawError {
    line: usize,
    cmd: Option<String>,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestSummary {
    pub frames: usize,
    pub errors: usize,
    pub first_error: Option<String>,
}

pub fn parse_manifest(text: &str) -> Result<ManifestSummary, serde_json::Error> {
    let manifest: RawManifest = serde_json::from_str(text)?;
    let first_error = manifest.errors.first().map(|entry| {
        let cmd = entry.cmd.as_deref().unwrap_or("unknown");
        format!("line {} ({cmd}): {}", entry.line, entry.message)
    });
    Ok(ManifestSummary {
        frames: manifest.frames.len(),
        errors: manifest.errors.len(),
        first_error,
    })
}
