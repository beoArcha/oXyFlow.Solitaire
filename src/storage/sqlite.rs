//! The `Storage` implementation over SQLite. Each method delegates to the module for its kind of
//! data and turns its internal `Fault` into `StorageError` at the boundary.

use oxysol_core::achievements::{CounterChange, Counters};
use oxysol_core::{GameOptions, Variant};
use oxysol_tui::EarnedAchievement;
use oxysol_tui::settings::seasons::Seasons;
use oxysol_tui::{
    AssistCounters, GameCounters, GameId, GameRecord, Outcome, Proof, SavedGame, Settings, Storage,
    StorageError, StoredGame,
};

use super::{SqliteStorage, counters, history, saved_game, settings};

impl Storage for SqliteStorage {
    fn damaged_database_set_aside(&self) -> bool {
        self.quarantined.is_some()
    }

    fn load_settings(&self) -> Result<Option<Settings>, StorageError> {
        Ok(settings::read(self)?)
    }

    fn stored_seasons(&self) -> Result<Option<Seasons>, StorageError> {
        Ok(settings::read_seasons(self)?)
    }

    fn save_settings(&mut self, new_settings: &Settings) -> Result<(), StorageError> {
        Ok(settings::write(self, new_settings)?)
    }

    fn load_game(&self) -> Result<Option<SavedGame>, StorageError> {
        Ok(saved_game::read_latest(self)?)
    }

    fn load_saved_game(&self, variant: Variant) -> Result<Option<SavedGame>, StorageError> {
        Ok(saved_game::read_variant(self, variant)?)
    }

    fn saved_games(&self) -> Result<Vec<StoredGame>, StorageError> {
        Ok(saved_game::read_all(self)?)
    }

    fn save_game(&mut self, game: &SavedGame) -> Result<(), StorageError> {
        Ok(saved_game::write(self, game)?)
    }

    fn clear_game(&mut self) -> Result<(), StorageError> {
        Ok(saved_game::remove_latest(self)?)
    }

    fn clear_saved_game(&mut self, variant: Variant, id: GameId) -> Result<(), StorageError> {
        Ok(saved_game::remove_variant(self, variant, id)?)
    }

    fn start_game(
        &mut self,
        variant: Variant,
        seed: u64,
        options: GameOptions,
        undo_allowed: bool,
    ) -> Result<GameId, StorageError> {
        Ok(history::insert(
            &mut self.conn,
            variant,
            seed,
            options.for_variant(variant),
            undo_allowed,
        )?)
    }

    fn finish_game(
        &mut self,
        id: GameId,
        outcome: Outcome,
        elapsed_ms: u64,
        moves: u32,
    ) -> Result<(), StorageError> {
        Ok(history::close(
            &mut self.conn,
            id,
            outcome,
            elapsed_ms,
            moves,
        )?)
    }

    fn record_restart(&mut self, id: GameId) -> Result<(), StorageError> {
        Ok(history::bump_restarts(&mut self.conn, id)?)
    }

    fn record_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), StorageError> {
        Ok(history::write_assist(&mut self.conn, id, assist)?)
    }

    fn record_proof(&mut self, id: GameId, proof: Proof) -> Result<(), StorageError> {
        Ok(history::write_proof(&mut self.conn, id, proof)?)
    }

    fn history(&self) -> Result<Vec<GameRecord>, StorageError> {
        Ok(history::read_all(&self.conn)?)
    }

    fn game_counters(&self, id: GameId) -> Result<Option<GameCounters>, StorageError> {
        Ok(history::game_counters(&self.conn, id)?)
    }

    fn best_win(
        &self,
        variant: Variant,
        undo_allowed: bool,
        exclude_id: GameId,
    ) -> Result<(Option<u64>, Option<u32>), StorageError> {
        Ok(history::best_win(
            &self.conn,
            variant,
            undo_allowed,
            exclude_id,
        )?)
    }

    fn clear_history(&mut self) -> Result<(), StorageError> {
        Ok(history::soft_delete_history(&mut self.conn)?)
    }

    fn apply_counters(&mut self, changes: &[CounterChange]) -> Result<Counters, StorageError> {
        Ok(counters::apply(&mut self.conn, changes)?)
    }

    fn counters(&self) -> Result<Counters, StorageError> {
        Ok(counters::read_all(&self.conn)?)
    }

    fn earned_achievements(&self) -> Result<Vec<EarnedAchievement>, StorageError> {
        Ok(counters::read_achievements(&self.conn)?)
    }

    fn record_achievement(&mut self, id: &str, earned_at_ms: i64) -> Result<bool, StorageError> {
        Ok(counters::record_achievement(
            &mut self.conn,
            id,
            earned_at_ms,
        )?)
    }
}
