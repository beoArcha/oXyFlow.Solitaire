//! An in-memory [`Storage`]: the test double for the TUI and the fallback when no database opens.

use std::collections::BTreeMap;

use oxysol_core::achievements::{CounterChange, Counters};
use oxysol_core::{GameOptions, Variant};

use super::{
    AssistCounters, EarnedAchievement, GameCounters, GameId, GameRecord, Outcome, SavedGame,
    Storage, StorageError, StoredGame,
};
use crate::settings::Settings;
use crate::settings::seasons::Seasons;
use crate::solver::Proof;

mod saved;
pub use saved::SavedDeals;

/// Unix milliseconds in one minute; the double has no clock, so a new row's start time is
/// its id times this.
const MILLIS_PER_MINUTE: i64 = 60_000;

/// One recorded deal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    pub id: GameId,
    pub variant: Variant,
    pub seed: u64,
    pub options: GameOptions,
    /// Unix milliseconds.
    pub started_at_ms: i64,
    pub undo_allowed: bool,
    pub finished: Option<(Outcome, u64)>,
    pub moves: Option<u32>,
    pub proof: Option<Proof>,
    pub counters: GameCounters,
    pub deleted: bool,
}

impl HistoryRow {
    /// A row of a game that is still open.
    pub fn open(id: i64, variant: Variant, seed: u64) -> Self {
        Self {
            id: GameId(id),
            variant,
            seed,
            options: GameOptions::DEFAULT,
            started_at_ms: id * MILLIS_PER_MINUTE,
            undo_allowed: true,
            finished: None,
            moves: None,
            proof: None,
            counters: GameCounters::default(),
            deleted: false,
        }
    }

    /// A finished row with the given result, for tests that prefill the history.
    pub fn finished(
        id: i64,
        variant: Variant,
        seed: u64,
        outcome: Outcome,
        elapsed_ms: u64,
    ) -> Self {
        Self {
            id: GameId(id),
            variant,
            seed,
            options: GameOptions::DEFAULT,
            started_at_ms: id * MILLIS_PER_MINUTE,
            undo_allowed: true,
            finished: Some((outcome, elapsed_ms)),
            moves: None,
            proof: None,
            counters: GameCounters::default(),
            deleted: false,
        }
    }

    fn record(&self) -> GameRecord {
        GameRecord {
            id: self.id,
            variant: self.variant,
            seed: self.seed,
            options: self.options,
            started_at_ms: self.started_at_ms,
            finished_at_ms: self
                .finished
                .map(|(_, elapsed_ms)| self.started_at_ms + i64::try_from(elapsed_ms).unwrap_or(0)),
            outcome: self.finished.map(|(outcome, _)| outcome),
            elapsed_ms: self.finished.map(|(_, elapsed_ms)| elapsed_ms),
            moves: self.moves,
            undo_allowed: self.undo_allowed,
            proof: self.proof,
            counters: self.counters,
        }
    }
}

/// Storage that keeps everything in memory. With `failing` set, every call fails, which lets
/// tests exercise the error paths. `settings_load_fails` fails only the settings load.
#[derive(Debug, Default)]
pub struct MemoryStorage {
    pub settings: Option<Settings>,
    /// Compatibility mirror of the most recently saved valid game. Tests may also seed a single
    /// game directly here at construction time.
    pub game: Option<SavedGame>,
    /// Per-variant unfinished deals, kept in sync with `game` by the `Storage` methods.
    pub saved: SavedDeals,
    pub history: Vec<HistoryRow>,
    pub counters: Counters,
    pub achievements: BTreeMap<String, i64>,
    pub failing: bool,
    pub failing_assist: bool,
    pub settings_load_fails: bool,
}

impl MemoryStorage {
    /// An empty storage that works.
    pub fn new() -> Self {
        Self::default()
    }

    fn check(&self) -> Result<(), StorageError> {
        if self.failing {
            return Err(StorageError::Backend {
                message: "injected failure".to_owned(),
            });
        }
        Ok(())
    }

    fn row_mut(&mut self, id: GameId) -> Result<&mut HistoryRow, StorageError> {
        self.history
            .iter_mut()
            .find(|row| row.id == id)
            .ok_or_else(|| StorageError::Corrupt {
                reason: format!("no game with id {}", id.0),
            })
    }
}

impl Storage for MemoryStorage {
    fn load_settings(&self) -> Result<Option<Settings>, StorageError> {
        if self.settings_load_fails {
            return Err(StorageError::Backend {
                message: "injected settings load failure".to_owned(),
            });
        }
        self.check()?;
        Ok(self.settings.clone())
    }

    fn stored_seasons(&self) -> Result<Option<Seasons>, StorageError> {
        self.check()?;
        Ok(self.settings.as_ref().map(|stored| stored.seasons.clone()))
    }

    fn save_settings(&mut self, settings: &Settings) -> Result<(), StorageError> {
        self.check()?;
        self.settings = Some(settings.clone());
        Ok(())
    }

    fn load_game(&self) -> Result<Option<SavedGame>, StorageError> {
        self.check()?;
        self.saved.load_latest(self.game.as_ref())
    }

    fn load_saved_game(&self, variant: Variant) -> Result<Option<SavedGame>, StorageError> {
        self.check()?;
        self.saved.load_variant(variant, self.game.as_ref())
    }

    fn saved_games(&self) -> Result<Vec<StoredGame>, StorageError> {
        self.check()?;
        self.saved.list(self.game.as_ref())
    }

    fn save_game(&mut self, game: &SavedGame) -> Result<(), StorageError> {
        self.check()?;
        self.saved.save(&mut self.game, game)
    }

    fn clear_game(&mut self) -> Result<(), StorageError> {
        self.check()?;
        self.saved.clear_latest(&mut self.game)
    }

    fn clear_saved_game(&mut self, variant: Variant) -> Result<(), StorageError> {
        self.check()?;
        self.saved.clear_variant(&mut self.game, variant)
    }

    fn start_game(
        &mut self,
        variant: Variant,
        seed: u64,
        options: GameOptions,
        undo_allowed: bool,
    ) -> Result<GameId, StorageError> {
        self.check()?;
        let id = GameId(i64::try_from(self.history.len()).unwrap_or(i64::MAX - 1) + 1);
        self.history.push(HistoryRow {
            id,
            variant,
            seed,
            options: options.for_variant(variant),
            started_at_ms: id.0 * MILLIS_PER_MINUTE,
            undo_allowed,
            finished: None,
            moves: None,
            proof: None,
            counters: GameCounters::default(),
            deleted: false,
        });
        Ok(id)
    }

    fn finish_game(
        &mut self,
        id: GameId,
        outcome: Outcome,
        elapsed_ms: u64,
        moves: u32,
    ) -> Result<(), StorageError> {
        self.check()?;
        let row = self.row_mut(id)?;
        row.finished = Some((outcome, elapsed_ms));
        row.moves = Some(moves);
        row.deleted = false;
        Ok(())
    }

    fn record_restart(&mut self, id: GameId) -> Result<(), StorageError> {
        self.check()?;
        let row = self.row_mut(id)?;
        row.counters.restarts = row.counters.restarts.saturating_add(1);
        Ok(())
    }

    fn record_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), StorageError> {
        self.check()?;
        if self.failing_assist {
            return Err(StorageError::Backend {
                message: "injected assist failure".to_owned(),
            });
        }
        self.row_mut(id)?.counters.assist = assist;
        Ok(())
    }

    fn record_proof(&mut self, id: GameId, proof: Proof) -> Result<(), StorageError> {
        self.check()?;
        self.row_mut(id)?.proof = Some(proof);
        Ok(())
    }

    fn history(&self) -> Result<Vec<GameRecord>, StorageError> {
        self.check()?;
        Ok(self
            .history
            .iter()
            .filter(|row| !row.deleted)
            .map(HistoryRow::record)
            .collect())
    }

    fn game_counters(&self, id: GameId) -> Result<Option<GameCounters>, StorageError> {
        self.check()?;
        Ok(self
            .history
            .iter()
            .find(|row| row.id == id && !row.deleted)
            .map(|row| row.counters))
    }

    fn best_win(
        &self,
        variant: Variant,
        undo_allowed: bool,
        exclude_id: GameId,
    ) -> Result<(Option<u64>, Option<u32>), StorageError> {
        self.check()?;
        let wins = || {
            self.history.iter().filter(|row| {
                !row.deleted
                    && row.id != exclude_id
                    && row.variant == variant
                    && row.undo_allowed == undo_allowed
                    && matches!(row.finished, Some((Outcome::Won, _)))
            })
        };
        let best_time = wins()
            .filter_map(|row| row.finished.map(|(_, elapsed_ms)| elapsed_ms))
            .min();
        let fewest_moves = wins().filter_map(|row| row.moves).min();
        Ok((best_time, fewest_moves))
    }

    fn clear_history(&mut self) -> Result<(), StorageError> {
        self.check()?;
        for row in &mut self.history {
            row.deleted = true;
        }
        Ok(())
    }

    fn apply_counters(&mut self, changes: &[CounterChange]) -> Result<Counters, StorageError> {
        self.check()?;
        Ok(self.counters.apply_all(changes))
    }

    fn counters(&self) -> Result<Counters, StorageError> {
        self.check()?;
        Ok(self.counters.clone())
    }

    fn earned_achievements(&self) -> Result<Vec<EarnedAchievement>, StorageError> {
        self.check()?;
        let mut earned: Vec<EarnedAchievement> = self
            .achievements
            .iter()
            .map(|(id, &earned_at_ms)| EarnedAchievement {
                id: id.clone(),
                earned_at_ms,
            })
            .collect();
        earned.sort_by(|left, right| {
            left.earned_at_ms
                .cmp(&right.earned_at_ms)
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(earned)
    }

    fn record_achievement(&mut self, id: &str, earned_at_ms: i64) -> Result<bool, StorageError> {
        self.check()?;
        if self.achievements.contains_key(id) {
            return Ok(false);
        }
        self.achievements.insert(id.to_owned(), earned_at_ms);
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
