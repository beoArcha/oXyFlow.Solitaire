//! The export of a game: a pure function from a `Session`, a view and a format to text — JSON
//! or TOML from one serde structure, with fields in contract order. The player view hides what the
//! player cannot see; the full view adds the seed and the moves played. The interface is not
//! involved here: the board exporter and the developer bridge both call this module for the bytes.

mod build;
mod file;
mod model;
mod rules;
#[cfg(test)]
mod tests;

pub use file::FileExporter;
pub use model::{Counters, Export, PileExport};
/// Re-exported from `oxysol-tui` so the exporter and the UI share one definition of view and format.
pub use oxysol_tui::{ExportFormat as Format, ExportView as View};

use oxysol_core::Session;
use thiserror::Error;

/// The version of the export format. A renamed or removed field raises it; a new optional
/// field does not.
pub const FORMAT_VERSION: u32 = 1;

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
