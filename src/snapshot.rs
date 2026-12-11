//! The export of a game (P8-37, decision T-77): a pure function from a `Session`, a view
//! and a format to text — JSON or TOML from one serde structure, fields in the order of
//! P8-34. The player view hides what the player cannot see; the full view adds the seed and
//! the moves played. The interface is not involved here: P8-40 asks for these bytes from
//! the board, P8-41 beside the developer pictures.

mod build;
mod model;
mod rules;
#[cfg(test)]
mod tests;

pub use model::{Counters, Export, PileExport};

use oxysol_core::Session;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The version of the export format. A renamed or removed field raises it; a new optional
/// field does not.
pub const FORMAT_VERSION: u32 = 1;

/// Which knowledge an export carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum View {
    /// The default: face-down cards are `XX`, the stock gives only its count, and there is
    /// no seed and no move history.
    Player,
    /// Every card, the stock in order, the seed and the moves from the start.
    Full,
}

/// The text format of an export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    /// JSON, the base format.
    Json,
    /// TOML, written from the same structure.
    Toml,
}

/// Why an export text could not be written.
#[derive(Debug, Error)]
pub enum SnapshotError {
    /// The structure is not valid JSON.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// The structure is not valid TOML.
    #[error(transparent)]
    Toml(#[from] toml::ser::Error),
}

/// Makes the export of `session` in `view` and `format`. `elapsed_seconds` is the caller
/// measured game time — the session itself keeps no clock. The same game gives the same
/// bytes.
pub fn export(
    session: &Session,
    view: View,
    format: Format,
    elapsed_seconds: u64,
) -> Result<String, SnapshotError> {
    let export = build::build(session, view, elapsed_seconds);
    let text = match format {
        Format::Json => serde_json::to_string_pretty(&export)?,
        Format::Toml => toml::to_string(&export)?,
    };
    Ok(with_final_newline(text))
}

fn with_final_newline(mut text: String) -> String {
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text
}
