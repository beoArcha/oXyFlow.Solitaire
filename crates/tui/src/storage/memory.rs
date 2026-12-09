//! An in-memory [`Storage`]: the test double for the TUI and the fallback when no database opens.

use std::collections::BTreeMap;

use oxysol_core::achievements::{CounterChange, Counters};
use oxysol_core::{GameOptions, Variant};

use super::{
    AssistCounters, EarnedAchievement, GameCounters, GameId, GameRecord, Outcome, SavedGame,
    Storage, StorageError,
};
use crate::settings::Settings;
use crate::solver::Proof;

/// One recorded deal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    pub id: GameId,
    pub variant: Variant,
    pub seed: u64,
    pub options: GameOptions,
    /// Unix milliseconds; the double has no clock, so a new row gets `id * 60_000`.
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
            started_at_ms: id * 60_000,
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
            started_at_ms: id * 60_000,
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
/// tests exercise the error paths.
#[derive(Debug, Default)]
pub struct MemoryStorage {
    pub settings: Option<Settings>,
    pub game: Option<SavedGame>,
    pub history: Vec<HistoryRow>,
    pub counters: Counters,
    pub achievements: BTreeMap<String, i64>,
    pub failing: bool,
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
}

impl Storage for MemoryStorage {
    fn load_settings(&self) -> Result<Option<Settings>, StorageError> {
        self.check()?;
        Ok(self.settings.clone())
    }

    fn save_settings(&mut self, settings: &Settings) -> Result<(), StorageError> {
        self.check()?;
        self.settings = Some(settings.clone());
        Ok(())
    }

    fn load_game(&self) -> Result<Option<SavedGame>, StorageError> {
        self.check()?;
        Ok(self.game.clone())
    }

    fn save_game(&mut self, game: &SavedGame) -> Result<(), StorageError> {
        self.check()?;
        self.game = Some(game.clone());
        Ok(())
    }

    fn clear_game(&mut self) -> Result<(), StorageError> {
        self.check()?;
        self.game = None;
        Ok(())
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
            started_at_ms: id.0 * 60_000,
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
        match self.history.iter_mut().find(|row| row.id == id) {
            Some(row) => {
                row.finished = Some((outcome, elapsed_ms));
                row.moves = Some(moves);
                row.deleted = false;
                Ok(())
            }
            None => Err(StorageError::Corrupt {
                reason: format!("no game with id {}", id.0),
            }),
        }
    }

    fn record_restart(&mut self, id: GameId) -> Result<(), StorageError> {
        self.check()?;
        match self.history.iter_mut().find(|row| row.id == id) {
            Some(row) => {
                row.counters.restarts = row.counters.restarts.saturating_add(1);
                Ok(())
            }
            None => Err(StorageError::Corrupt {
                reason: format!("no game with id {}", id.0),
            }),
        }
    }

    fn record_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), StorageError> {
        self.check()?;
        match self.history.iter_mut().find(|row| row.id == id) {
            Some(row) => {
                row.counters.assist = assist;
                Ok(())
            }
            None => Err(StorageError::Corrupt {
                reason: format!("no game with id {}", id.0),
            }),
        }
    }

    fn record_proof(&mut self, id: GameId, proof: Proof) -> Result<(), StorageError> {
        self.check()?;
        match self.history.iter_mut().find(|row| row.id == id) {
            Some(row) => {
                row.proof = Some(proof);
                Ok(())
            }
            None => Err(StorageError::Corrupt {
                reason: format!("no game with id {}", id.0),
            }),
        }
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
