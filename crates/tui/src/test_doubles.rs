//! Test doubles shared by the crate tests and the headless driver: observable in-memory storage,
//! a recording clipboard and the sound styles of the test application.

use std::cell::RefCell;
use std::rc::Rc;
#[cfg(test)]
use std::time::Duration;

use oxysol_core::Variant;
use oxysol_core::achievements::{CounterChange, Counters};

#[cfg(test)]
use crate::audio::PieceInfo;
use crate::audio::StyleInfo;
use crate::clipboard::{Clipboard, ClipboardError};
use crate::export::{ExportError, ExportFormat, ExportRequest, ExportView, Exporter};
use crate::settings::Settings;
use crate::settings::seasons::Seasons;
use crate::solver::Proof;
use crate::storage::memory::MemoryStorage;
use crate::storage::{
    AssistCounters, EarnedAchievement, GameCounters, GameId, GameRecord, Outcome, SavedGame,
    Storage, StorageError, StoredGame,
};

/// In-memory storage whose state stays readable and writable through the shared handle.
pub struct SharedStorage(pub Rc<RefCell<MemoryStorage>>);

impl Storage for SharedStorage {
    fn load_settings(&self) -> Result<Option<Settings>, StorageError> {
        self.0.borrow().load_settings()
    }

    fn stored_seasons(&self) -> Result<Option<Seasons>, StorageError> {
        self.0.borrow().stored_seasons()
    }

    fn save_settings(&mut self, settings: &Settings) -> Result<(), StorageError> {
        self.0.borrow_mut().save_settings(settings)
    }

    fn load_game(&self) -> Result<Option<SavedGame>, StorageError> {
        self.0.borrow().load_game()
    }

    fn load_saved_game(&self, variant: Variant) -> Result<Option<SavedGame>, StorageError> {
        self.0.borrow().load_saved_game(variant)
    }

    fn saved_games(&self) -> Result<Vec<StoredGame>, StorageError> {
        self.0.borrow().saved_games()
    }

    fn save_game(&mut self, game: &SavedGame) -> Result<(), StorageError> {
        self.0.borrow_mut().save_game(game)
    }

    fn clear_game(&mut self) -> Result<(), StorageError> {
        self.0.borrow_mut().clear_game()
    }

    fn clear_saved_game(&mut self, variant: Variant, id: GameId) -> Result<(), StorageError> {
        self.0.borrow_mut().clear_saved_game(variant, id)
    }

    fn start_game(
        &mut self,
        variant: Variant,
        seed: u64,
        opts: oxysol_core::GameOptions,
        undo: bool,
    ) -> Result<GameId, StorageError> {
        self.0.borrow_mut().start_game(variant, seed, opts, undo)
    }

    fn finish_game(
        &mut self,
        id: GameId,
        outcome: Outcome,
        ms: u64,
        moves: u32,
    ) -> Result<(), StorageError> {
        self.0.borrow_mut().finish_game(id, outcome, ms, moves)
    }

    fn record_restart(&mut self, id: GameId) -> Result<(), StorageError> {
        self.0.borrow_mut().record_restart(id)
    }

    fn record_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), StorageError> {
        self.0.borrow_mut().record_assist(id, assist)
    }

    fn record_proof(&mut self, id: GameId, proof: Proof) -> Result<(), StorageError> {
        self.0.borrow_mut().record_proof(id, proof)
    }

    fn history(&self) -> Result<Vec<GameRecord>, StorageError> {
        self.0.borrow().history()
    }

    fn game_counters(&self, id: GameId) -> Result<Option<GameCounters>, StorageError> {
        self.0.borrow().game_counters(id)
    }

    fn best_win(
        &self,
        variant: Variant,
        undo_allowed: bool,
        exclude_id: GameId,
    ) -> Result<(Option<u64>, Option<u32>), StorageError> {
        self.0.borrow().best_win(variant, undo_allowed, exclude_id)
    }

    fn clear_history(&mut self) -> Result<(), StorageError> {
        self.0.borrow_mut().clear_history()
    }

    fn apply_counters(&mut self, changes: &[CounterChange]) -> Result<Counters, StorageError> {
        self.0.borrow_mut().apply_counters(changes)
    }

    fn counters(&self) -> Result<Counters, StorageError> {
        self.0.borrow().counters()
    }

    fn earned_achievements(&self) -> Result<Vec<EarnedAchievement>, StorageError> {
        self.0.borrow().earned_achievements()
    }

    fn record_achievement(&mut self, id: &str, earned_at_ms: i64) -> Result<bool, StorageError> {
        self.0.borrow_mut().record_achievement(id, earned_at_ms)
    }
}

/// What the recording clipboard was asked to copy.
#[derive(Debug, Default)]
pub struct ClipboardLog {
    /// Every text copied, in order.
    pub copies: Vec<String>,
    /// While set, every copy fails without recording the text.
    pub failing: bool,
}

/// Clipboard double that records copied texts and can be told to fail.
pub struct RecordingClipboard(pub Rc<RefCell<ClipboardLog>>);

impl Clipboard for RecordingClipboard {
    fn copy(&mut self, text: &str) -> Result<(), ClipboardError> {
        let mut log = self.0.borrow_mut();
        if log.failing {
            return Err(ClipboardError::Unavailable);
        }
        log.copies.push(text.to_owned());
        Ok(())
    }
}

/// One export a test application was asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportedGame {
    /// The stable name of the variant asked for.
    pub game: String,
    pub view: ExportView,
    pub format: ExportFormat,
    pub elapsed_seconds: u64,
}

/// What the recording exporter was asked for.
#[derive(Debug, Default)]
pub struct ExporterLog {
    /// Every export, in order.
    pub exports: Vec<ExportedGame>,
    /// While set, every export fails and no request is recorded.
    pub failing: bool,
}

/// Folder the recording exporter reports for its written files.
pub const RECORDED_EXPORT_FOLDER: &str = "~/AppData/Roaming/oXyFlow/oXySol/snapshots";

/// Exporter double: records each request and names the file it "wrote".
pub struct RecordingExporter(pub Rc<RefCell<ExporterLog>>);

impl Exporter for RecordingExporter {
    fn export(&mut self, request: ExportRequest<'_>) -> Result<String, ExportError> {
        let mut log = self.0.borrow_mut();
        if log.failing {
            return Err(ExportError::Unavailable);
        }
        let game = request.session.variant().spec().name.to_owned();
        log.exports.push(ExportedGame {
            game: game.clone(),
            view: request.view,
            format: request.format,
            elapsed_seconds: request.elapsed_seconds,
        });
        Ok(format!(
            "{RECORDED_EXPORT_FOLDER}/{game}-20261212-101530.json"
        ))
    }
}

/// The sound styles of the application in tests: the two embedded ones, in their order.
pub fn sound_styles() -> Vec<StyleInfo> {
    [("default", "Default"), ("retro", "Retro")]
        .into_iter()
        .map(|(id, name)| StyleInfo {
            id: id.to_owned(),
            name: name.to_owned(),
        })
        .collect()
}

/// The music and win pieces of the embedded library in tests, with their English titles, tags and
/// a length.
#[cfg(test)]
pub fn sound_pieces() -> Vec<PieceInfo> {
    [
        (
            "calm_001",
            "Quiet Foundation",
            &["music", "in-game", "calm"][..],
            96,
        ),
        (
            "calm_002",
            "Lifting Mist",
            &["music", "in-game", "calm"][..],
            104,
        ),
        (
            "calm_003",
            "Green Wave",
            &["music", "in-game", "calm"][..],
            112,
        ),
        (
            "electro_001",
            "Stock Pulse",
            &["music", "in-game", "electro"][..],
            88,
        ),
        (
            "electro_002",
            "Raise the Floor",
            &["music", "in-game", "electro"][..],
            93,
        ),
        (
            "jazz_001",
            "Blue Tableau",
            &["music", "in-game", "jazz"][..],
            105,
        ),
        (
            "jazz_002",
            "Two Sugars",
            &["music", "in-game", "jazz"][..],
            107,
        ),
        (
            "pop_001",
            "Open Columns",
            &["music", "in-game", "pop"][..],
            98,
        ),
        (
            "pop_002",
            "Windows Down",
            &["music", "in-game", "pop"][..],
            101,
        ),
        ("drum_roll_1", "Full Table", &["win", "drums"][..], 12),
        ("drum_roll_2", "Last Card Home", &["win", "drums"][..], 14),
        ("trumpets_1", "Kings in Order", &["win", "trumpets"][..], 16),
        ("trumpets_2", "Royal Finish", &["win", "trumpets"][..], 18),
    ]
    .into_iter()
    .map(piece)
    .collect()
}

/// The win pieces of the winter holidays, which are not among [`sound_pieces`].
#[cfg(test)]
pub(crate) fn winter_win_pieces() -> Vec<PieceInfo> {
    [
        (
            "fireworks_eve",
            "The Old Year Goes",
            &["win", "drums", "winter"][..],
            13,
        ),
        (
            "eve_of_yule",
            "Stockings by the Fire",
            &["win", "trumpets", "winter"][..],
            12,
        ),
        (
            "snowman_bow",
            "March of the Snowmen",
            &["win", "drums", "winter"][..],
            14,
        ),
        (
            "skaters_pond",
            "Skaters on the Ice",
            &["win", "trumpets", "winter"][..],
            15,
        ),
    ]
    .into_iter()
    .map(piece)
    .collect()
}

#[cfg(test)]
fn piece((id, title, tags, seconds): (&str, &str, &[&str], u64)) -> PieceInfo {
    PieceInfo {
        id: id.to_owned(),
        title: title.to_owned(),
        tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
        length: Duration::from_secs(seconds),
    }
}
