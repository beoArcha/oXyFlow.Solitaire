//! The persistence contract. The application (`oxysol`) implements it over SQLite; the TUI only
//! calls it and decides how to react to a failure (alert, defaults) and logs it there.

use oxysol_core::achievements::{CounterChange, Counters};
use oxysol_core::{GameOptions, SessionRecord, Variant};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::settings::Settings;
use crate::settings::seasons::Seasons;
use crate::solver::Proof;

#[cfg(test)]
mod achievement_tests;
pub mod counters;
pub mod memory;

pub use counters::AssistCounters;

/// One earned achievement as persisted in storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarnedAchievement {
    pub id: String,
    /// UTC, Unix milliseconds supplied by the caller's clock.
    pub earned_at_ms: i64,
}

/// Identifier of one dealt game in the history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GameId(pub i64);

/// How a recorded game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Won,
    Abandoned,
}

/// The counters kept with one history row. A later counter is a new field here, so the
/// [`Storage`] trait keeps its shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GameCounters {
    /// Restarts of a game played without undo. A game with undo never counts one, so it stays 0.
    pub restarts: u32,
    /// Who made the moves: the player or the automatic moves.
    pub assist: AssistCounters,
}

/// One dealt game as recorded in the history.
///
/// `moves` counts the moves in the line of play when the game ended: each executed move is one,
/// an undo takes its move back and a redo puts it again (so it is the history cursor). Rows
/// written before the count existed have `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRecord {
    pub id: GameId,
    pub variant: Variant,
    pub seed: u64,
    /// The rule options of the game; rows from before them read as the defaults.
    pub options: GameOptions,
    /// UTC, Unix milliseconds.
    pub started_at_ms: i64,
    /// UTC, Unix milliseconds; `None` while the game is open.
    pub finished_at_ms: Option<i64>,
    pub outcome: Option<Outcome>,
    pub elapsed_ms: Option<u64>,
    pub moves: Option<u32>,
    /// Whether undo and redo were available in this game.
    pub undo_allowed: bool,
    /// What the solver said about the deal; `None` while it has not been checked.
    pub proof: Option<Proof>,
    pub counters: GameCounters,
}

const fn undo_allowed_by_default() -> bool {
    true
}

/// The game that resumes on the next start. `undo_allowed` is the undo mode the game was dealt
/// with; a save written before the mode existed loads as `true`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedGame {
    pub id: GameId,
    pub record: SessionRecord,
    pub elapsed_ms: u64,
    #[serde(default = "undo_allowed_by_default")]
    pub undo_allowed: bool,
}

/// One row of the per-game saved deals, newest save first.
#[derive(Debug)]
pub struct StoredGame {
    /// The variant stored in the row's key, when this build recognizes it.
    pub variant: Option<Variant>,
    /// The `game_id` stored in the row, known even when the saved record cannot be read.
    pub id: GameId,
    /// The saved game, or why this single row could not be read.
    pub game: Result<SavedGame, StorageError>,
}

/// Why a storage operation failed. A missing value is `Ok(None)`, never an error.
///
/// The backend's own error type cannot appear here (the TUI must not depend on `rusqlite`), so an
/// implementation maps it to `Backend` with the message, or to `Corrupt` / `Incompatible`.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("storage I/O failed")]
    Io(#[from] std::io::Error),
    #[error("stored data is unreadable: {reason}")]
    Corrupt { reason: String },
    #[error("stored data has schema version {found}, this build supports up to {supported}")]
    Incompatible { found: u32, supported: u32 },
    #[error("storage backend failed: {message}")]
    Backend { message: String },
}

/// Settings, the saved game and the game history behind one interface.
pub trait Storage {
    /// Whether a corrupt database was set aside at open. The TUI shows an alert about it;
    /// it never sees the storage path.
    fn damaged_database_set_aside(&self) -> bool {
        false
    }
    /// The stored settings, `None` on a first run.
    fn load_settings(&self) -> Result<Option<Settings>, StorageError>;
    /// What is stored about the seasons now, which another open window may have changed since
    /// [`Self::load_settings`]. The caller takes it over in place of the seasons it knew. The other
    /// settings are not loaded by it, so the next save still knows what this window changed.
    fn stored_seasons(&self) -> Result<Option<Seasons>, StorageError>;
    /// Replaces the stored settings.
    fn save_settings(&mut self, settings: &Settings) -> Result<(), StorageError>;
    /// The most recently saved unfinished deal to resume, if any.
    fn load_game(&self) -> Result<Option<SavedGame>, StorageError>;
    /// The unfinished deal stored for `variant`, if any.
    fn load_saved_game(&self, variant: Variant) -> Result<Option<SavedGame>, StorageError>;
    /// Every stored unfinished deal, newest save first. A damaged row fails only its own entry.
    fn saved_games(&self) -> Result<Vec<StoredGame>, StorageError>;
    /// Saves the unfinished deal under its own variant, marking it as the most recently played.
    /// When the variant already holds a deal with a higher `GameId`, the newer deal keeps the
    /// slot and this call succeeds quietly.
    fn save_game(&mut self, game: &SavedGame) -> Result<(), StorageError>;
    /// Removes the most recently saved unfinished deal, leaving all other variants untouched.
    fn clear_game(&mut self) -> Result<(), StorageError>;
    /// Removes the unfinished deal stored for `variant` only when its `GameId` matches `id`,
    /// leaving newer deals and all other variants untouched.
    fn clear_saved_game(&mut self, variant: Variant, id: GameId) -> Result<(), StorageError>;
    /// Records a new deal in the history and returns its id. `options` are the rule options of the
    /// game (normalized to `variant`) and `undo_allowed` is the undo mode of
    /// the game.
    fn start_game(
        &mut self,
        variant: Variant,
        seed: u64,
        options: GameOptions,
        undo_allowed: bool,
    ) -> Result<GameId, StorageError>;
    /// Closes a history row with its outcome, playing time and move count.
    fn finish_game(
        &mut self,
        id: GameId,
        outcome: Outcome,
        elapsed_ms: u64,
        moves: u32,
    ) -> Result<(), StorageError>;
    /// Adds one to the restart count of a history row, when the player restarts a game that is
    /// played without undo. It is written at once, so a quit or a crash cannot lose it.
    fn record_restart(&mut self, id: GameId) -> Result<(), StorageError>;
    /// Replaces the assist counters of a history row with the running game's totals.
    fn record_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), StorageError>;
    /// Records what the solver found out about the deal of a history row.
    fn record_proof(&mut self, id: GameId, proof: Proof) -> Result<(), StorageError>;
    /// Every recorded game in start order, oldest first.
    fn history(&self) -> Result<Vec<GameRecord>, StorageError>;
    /// The counters of one recorded game; `None` when there is no such row or it is deleted.
    fn game_counters(&self, id: GameId) -> Result<Option<GameCounters>, StorageError>;
    /// The shortest playing time and the fewest moves of the won games of `variant` in the undo
    /// mode `undo_allowed`, without the game `exclude_id` and without deleted, open or lost
    /// rows. Each answer is `None` when no such win has that value.
    fn best_win(
        &self,
        variant: Variant,
        undo_allowed: bool,
        exclude_id: GameId,
    ) -> Result<(Option<u64>, Option<u32>), StorageError>;
    /// Marks every recorded game in the history as deleted (soft delete); saved deals are kept.
    fn clear_history(&mut self) -> Result<(), StorageError>;
    /// Applies counter changes atomically in one transaction and returns the new values of the
    /// changed counters.
    fn apply_counters(&mut self, changes: &[CounterChange]) -> Result<Counters, StorageError>;
    /// Every stored counter; keys unknown to this build are kept as stored.
    fn counters(&self) -> Result<Counters, StorageError>;
    /// Every earned achievement, oldest first; ids unknown to this build are kept as stored.
    fn earned_achievements(&self) -> Result<Vec<EarnedAchievement>, StorageError>;
    /// Records an achievement as earned at `earned_at_ms` (UTC, Unix milliseconds) when not already
    /// stored. Returns `true` when newly recorded and `false` when already present.
    fn record_achievement(&mut self, id: &str, earned_at_ms: i64) -> Result<bool, StorageError>;
}

#[cfg(test)]
mod tests {
    use oxysol_core::{Session, Variant};

    use super::*;

    #[test]
    fn a_save_written_before_the_undo_mode_existed_loads_with_undo_allowed() {
        let saved = SavedGame {
            id: GameId(1),
            record: Session::new(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 3)
                .record(),
            elapsed_ms: 10,
            undo_allowed: false,
        };
        let text = toml::to_string(&saved).unwrap_or_default();
        assert!(text.contains("undo_allowed = false"), "{text}");
        let old: String = text
            .lines()
            .filter(|line| !line.starts_with("undo_allowed"))
            .collect::<Vec<_>>()
            .join("\n");
        let loaded = toml::from_str::<SavedGame>(&old);
        assert!(
            matches!(loaded, Ok(ref game) if game.undo_allowed),
            "{loaded:?}"
        );
        let current = toml::from_str::<SavedGame>(&text);
        assert!(matches!(current, Ok(ref game) if *game == saved));
    }
}
