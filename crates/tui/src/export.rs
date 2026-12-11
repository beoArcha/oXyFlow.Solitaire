//! The export contract. The application (`oxysol`) makes the text and writes the file; the TUI only
//! asks for one and shows the name of the file it got back.
//!
//! The view and the format are settings of their own (a later card); until then the board asks for
//! the player view in JSON, which [`DEFAULT_EXPORT_VIEW`] and [`DEFAULT_EXPORT_FORMAT`] fix.

use std::path::PathBuf;

use oxysol_core::Session;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Which knowledge an export carries. The player view hides what the player cannot see; the full
/// view is for a fault report.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportView {
    /// The default: face-down cards, the stock order and the seed stay hidden.
    #[default]
    Player,
    /// Every card, the stock in order, the seed and the moves played.
    Full,
}

/// The text format of an export.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    /// JSON, the base format.
    #[default]
    Json,
    /// TOML, written from the same structure.
    Toml,
}

/// The view the board asks for while there is no setting for it.
pub const DEFAULT_EXPORT_VIEW: ExportView = ExportView::Player;
/// The format the board asks for while there is no setting for it.
pub const DEFAULT_EXPORT_FORMAT: ExportFormat = ExportFormat::Json;

/// Why an export was not written.
#[derive(Debug, Error)]
pub enum ExportError {
    /// No writer is installed: every call fails.
    #[error("no export writer is available")]
    Unavailable,
    /// The text could not be made or the file could not be written; the source says which.
    #[error("the export could not be written")]
    Io(#[from] std::io::Error),
    /// Every name of this second is taken.
    #[error("no free name was found for the export")]
    NoFreeName,
}

/// Everything one export asks for. A session keeps no clock, so the measured time comes along.
#[derive(Clone, Copy)]
pub struct ExportRequest<'a> {
    pub session: &'a Session,
    pub view: ExportView,
    pub format: ExportFormat,
    pub elapsed_seconds: u64,
}

/// Writes the export of a game in progress beside the database. Implementations must never block
/// for long and never fail the game.
pub trait Exporter {
    /// Writes the export and returns the file it wrote; the caller shows the name only.
    fn export(&mut self, request: ExportRequest<'_>) -> Result<PathBuf, ExportError>;
}

/// An exporter that is never there: every export fails with [`ExportError::Unavailable`].
#[derive(Debug, Default, Clone, Copy)]
pub struct NullExporter;

impl Exporter for NullExporter {
    fn export(&mut self, _request: ExportRequest<'_>) -> Result<PathBuf, ExportError> {
        Err(ExportError::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use oxysol_core::{DrawCount, Session, Variant};

    use super::*;

    fn session() -> Session {
        Session::new(Variant::Klondike(DrawCount::One), 7)
    }

    #[test]
    fn the_board_asks_for_the_player_view_in_json_until_a_setting_exists() {
        assert_eq!(DEFAULT_EXPORT_VIEW, ExportView::Player);
        assert_eq!(DEFAULT_EXPORT_FORMAT, ExportFormat::Json);
        assert_eq!(ExportView::default(), ExportView::Player);
        assert_eq!(ExportFormat::default(), ExportFormat::Json);
    }

    #[test]
    fn the_null_exporter_always_fails() {
        let game = session();
        let request = ExportRequest {
            session: &game,
            view: DEFAULT_EXPORT_VIEW,
            format: DEFAULT_EXPORT_FORMAT,
            elapsed_seconds: 0,
        };
        assert!(matches!(
            NullExporter.export(request),
            Err(ExportError::Unavailable)
        ));
    }
}
