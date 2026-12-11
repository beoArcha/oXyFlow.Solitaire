//! The `manifest.json` written at the end of a `--dev-script` run: what the run saw and produced.
//! Every path in it is relative to the output folder and uses `/` as separator.

use std::io;
use std::path::Path;

use oxysol_tui::LayoutWarning;
use serde::Serialize;

use super::BridgeError;
use super::images;

/// Name of the manifest file in the output folder.
pub const MANIFEST_FILE: &str = "manifest.json";

/// One terminal size a `start` or `resize` gave the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Viewport {
    pub cols: u16,
    pub rows: u16,
}

/// One frame written by a `snapshot`; `width` and `height` are the pixels of the PNG.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FrameEntry {
    pub name: String,
    pub svg: String,
    pub png: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json: Option<String>,
    pub frame_id: u64,
    pub cols: u16,
    pub rows: u16,
    pub width: u32,
    pub height: u32,
}

/// A command that failed; `line` is its line number in the scenario, from 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErrorEntry {
    pub line: usize,
    pub cmd: Option<String>,
    pub message: String,
}

/// Why the script run exited with its status code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExitReason {
    Ok,
    CommandErrors,
    LintIssues,
}

/// The whole manifest of one run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Manifest {
    pub version: &'static str,
    pub scenario: String,
    pub seed: Option<u64>,
    pub viewports: Vec<Viewport>,
    pub elapsed_ms: u64,
    pub frames: Vec<FrameEntry>,
    pub errors: Vec<ErrorEntry>,
    pub warnings: Vec<LayoutWarning>,
    pub exit_reason: ExitReason,
}

impl Manifest {
    /// The manifest as pretty-printed JSON, ending with a line break.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let mut text = serde_json::to_string_pretty(self)?;
        text.push('\n');
        Ok(text)
    }
}

/// Writes `manifest` to `path` atomically; `path` must be in an existing folder.
pub fn write(path: &Path, manifest: &Manifest) -> Result<(), BridgeError> {
    let json = manifest.to_json().map_err(io::Error::other)?;
    images::write_atomic(path, json.as_bytes()).map_err(BridgeError::Manifest)
}
