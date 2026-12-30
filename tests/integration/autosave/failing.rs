//! A storage that accepts every write except the saved game, to check that a failing autosave
//! alerts once and the game goes on.

use oxysol::storage::SqliteStorage;
use oxysol_core::achievements::{CounterChange, Counters};
use oxysol_core::{GameOptions, Variant};
use oxysol_tui::EarnedAchievement;
use oxysol_tui::settings::seasons::Seasons;
use oxysol_tui::{
    AssistCounters, GameCounters, GameId, GameRecord, Outcome, Proof, SavedGame, Settings, Storage,
    StorageError, StoredGame,
};

pub(super) struct FailingSaves(pub(super) SqliteStorage);

impl Storage for FailingSaves {
    fn load_settings(&self) -> Result<Option<Settings>, StorageError> {
        self.0.load_settings()
    }

    fn stored_seasons(&self) -> Result<Option<Seasons>, StorageError> {
        self.0.stored_seasons()
    }

    fn save_settings(&mut self, settings: &Settings) -> Result<(), StorageError> {
        self.0.save_settings(settings)
    }

    fn load_game(&self) -> Result<Option<SavedGame>, StorageError> {
        self.0.load_game()
    }

    fn load_saved_game(&self, variant: Variant) -> Result<Option<SavedGame>, StorageError> {
        self.0.load_saved_game(variant)
    }

    fn saved_games(&self) -> Result<Vec<StoredGame>, StorageError> {
        self.0.saved_games()
    }

    fn save_game(&mut self, _game: &SavedGame) -> Result<(), StorageError> {
        Err(StorageError::Backend {
            message: "disk is full".to_owned(),
        })
    }

    fn clear_game(&mut self) -> Result<(), StorageError> {
        self.0.clear_game()
    }

    fn clear_saved_game(&mut self, variant: Variant, id: GameId) -> Result<(), StorageError> {
        self.0.clear_saved_game(variant, id)
    }

    fn start_game(
        &mut self,
        variant: Variant,
        seed: u64,
        options: GameOptions,
        undo_allowed: bool,
    ) -> Result<GameId, StorageError> {
        self.0.start_game(variant, seed, options, undo_allowed)
    }

    fn finish_game(
        &mut self,
        id: GameId,
        outcome: Outcome,
        elapsed_ms: u64,
        moves: u32,
    ) -> Result<(), StorageError> {
        self.0.finish_game(id, outcome, elapsed_ms, moves)
    }

    fn record_restart(&mut self, id: GameId) -> Result<(), StorageError> {
        self.0.record_restart(id)
    }

    fn record_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), StorageError> {
        self.0.record_assist(id, assist)
    }

    fn record_proof(&mut self, id: GameId, proof: Proof) -> Result<(), StorageError> {
        self.0.record_proof(id, proof)
    }

    fn history(&self) -> Result<Vec<GameRecord>, StorageError> {
        self.0.history()
    }

    fn game_counters(&self, id: GameId) -> Result<Option<GameCounters>, StorageError> {
        self.0.game_counters(id)
    }

    fn best_win(
        &self,
        variant: Variant,
        undo_allowed: bool,
        exclude_id: GameId,
    ) -> Result<(Option<u64>, Option<u32>), StorageError> {
        self.0.best_win(variant, undo_allowed, exclude_id)
    }

    fn clear_history(&mut self) -> Result<(), StorageError> {
        self.0.clear_history()
    }

    fn apply_counters(&mut self, changes: &[CounterChange]) -> Result<Counters, StorageError> {
        self.0.apply_counters(changes)
    }

    fn counters(&self) -> Result<Counters, StorageError> {
        self.0.counters()
    }

    fn earned_achievements(&self) -> Result<Vec<EarnedAchievement>, StorageError> {
        self.0.earned_achievements()
    }

    fn record_achievement(&mut self, id: &str, earned_at_ms: i64) -> Result<bool, StorageError> {
        self.0.record_achievement(id, earned_at_ms)
    }
}
