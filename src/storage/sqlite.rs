//! The `Storage` implementation. Each operation is a private function returning the internal
//! `Fault`; the trait methods convert it to `StorageError` at the boundary.

use std::path::Path;

use oxysol_core::achievements::{CounterChange, Counters};
use oxysol_core::{GameOptions, SessionRecord, Variant};
use oxysol_tui::storage::EarnedAchievement;
use oxysol_tui::{
    AssistCounters, GameCounters, GameId, GameRecord, Outcome, Proof, SavedGame, Settings, Storage,
    StorageError,
};
use rusqlite::{Connection, OptionalExtension, params};

use super::convert::{
    count_to_column, millis_from_column, millis_to_column, now_millis, options_to_column,
    outcome_to_column, proof_to_column, seed_to_column, variant_to_column,
};
use super::error::Fault;
use super::{SqliteStorage, counters, history, settings_merge, settings_read};

const APP_VERSION: &str = env!("OXYSOL_VERSION");

/// The locale id saved in the settings at `file`, if any. Opens the database read-only and
/// never creates the file, for the messages printed before the game starts. A file of a newer
/// schema version is not opened at all, so nothing beside it is touched either.
pub fn saved_locale_id(file: &Path) -> Option<String> {
    if !file.is_file() {
        return None;
    }
    if super::schema::user_version_in_header(file)
        .is_some_and(|found| found > super::schema::supported_version())
    {
        return None;
    }
    let conn =
        Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    let json: Option<String> = conn
        .query_row("SELECT json FROM settings WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()
        .ok()?;
    serde_json::from_str::<serde_json::Value>(json.as_deref()?)
        .ok()?
        .get("locale")?
        .as_str()
        .map(str::to_owned)
}

impl SqliteStorage {
    fn read_settings(&self) -> Result<Option<Settings>, Fault> {
        let json: Option<String> = self
            .conn
            .query_row("SELECT json FROM settings WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        let Some(text) = json else {
            return Ok(None);
        };
        let value: serde_json::Value = serde_json::from_str(&text)?;
        let (settings, bad) = settings_read::read(&value)?;
        for key in &bad {
            tracing::warn!(key = %key, "stored setting could not be read; using its default");
        }
        let kept = settings_read::sanitized(&value, &settings, &bad);
        self.kept_settings.replace(Some(kept));
        Ok(Some(settings))
    }

    fn write_settings(&mut self, settings: &Settings) -> Result<(), Fault> {
        let new_json = serde_json::to_value(settings)?;
        let tx = self.conn.transaction()?;
        let stored: Option<String> = tx
            .query_row("SELECT json FROM settings WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        let json = match stored {
            Some(text) => {
                let kept = self.kept_settings.borrow();
                settings_merge::merged_json(&text, kept.as_ref(), &new_json)
            }
            None => new_json.clone(),
        };
        tx.execute(
            "INSERT OR REPLACE INTO settings (id, json) VALUES (1, ?1)",
            params![serde_json::to_string(&json)?],
        )?;
        tx.commit()?;
        self.kept_settings.replace(Some(new_json));
        Ok(())
    }

    fn read_game(&self) -> Result<Option<SavedGame>, Fault> {
        let row: Option<(i64, String, i64, Option<i64>)> = self
            .conn
            .query_row(
                "SELECT s.game_id, s.record, s.elapsed_ms, g.undo_allowed
                 FROM saved_game s LEFT JOIN games g ON g.id = s.game_id
                 WHERE s.id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;
        let Some((id, record, elapsed_ms, undo_allowed)) = row else {
            return Ok(None);
        };
        let record: SessionRecord = serde_json::from_str(&record)?;
        Ok(Some(SavedGame {
            id: GameId(id),
            record,
            elapsed_ms: millis_from_column(elapsed_ms)?,
            undo_allowed: undo_allowed.is_none_or(|flag| flag != 0),
        }))
    }

    /// The undo mode of a saved game is the one of its `games` row, written when the game was
    /// dealt, so the saved record needs no column of its own.
    fn write_game(&mut self, game: &SavedGame) -> Result<(), Fault> {
        let record = serde_json::to_string(&game.record)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO saved_game (id, game_id, record, elapsed_ms, app_version)
             VALUES (1, ?1, ?2, ?3, ?4)",
            params![
                game.id.0,
                record,
                millis_to_column(game.elapsed_ms),
                APP_VERSION
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    fn remove_game(&mut self) -> Result<(), Fault> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM saved_game WHERE id = 1", [])?;
        tx.commit()?;
        Ok(())
    }

    fn insert_game(
        &mut self,
        variant: Variant,
        seed: u64,
        options: GameOptions,
        undo_allowed: bool,
    ) -> Result<GameId, Fault> {
        let variant = variant_to_column(variant)?;
        let options = options_to_column(options)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO games (variant, seed, started_at, undo_allowed, options)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                variant,
                seed_to_column(seed),
                now_millis(),
                i64::from(undo_allowed),
                options
            ],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(GameId(id))
    }

    fn close_game(
        &mut self,
        id: GameId,
        outcome: Outcome,
        elapsed_ms: u64,
        moves: u32,
    ) -> Result<(), Fault> {
        let tx = self.conn.transaction()?;
        let changed = tx.execute(
            "UPDATE games SET outcome = ?1, finished_at = ?2, elapsed_ms = ?3, moves = ?4, is_deleted = 0
             WHERE id = ?5",
            params![
                outcome_to_column(outcome),
                now_millis(),
                millis_to_column(elapsed_ms),
                count_to_column(moves),
                id.0
            ],
        )?;
        if changed == 0 {
            return Err(Fault::invalid(format!("no game with id {}", id.0)));
        }
        tx.commit()?;
        Ok(())
    }
}

impl SqliteStorage {
    fn bump_restarts(&mut self, id: GameId) -> Result<(), Fault> {
        let tx = self.conn.transaction()?;
        let changed = tx.execute(
            "UPDATE games SET restarts = restarts + 1 WHERE id = ?1",
            params![id.0],
        )?;
        if changed == 0 {
            return Err(Fault::invalid(format!("no game with id {}", id.0)));
        }
        tx.commit()?;
        Ok(())
    }

    fn write_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), Fault> {
        let tx = self.conn.transaction()?;
        let changed = tx.execute(
            "UPDATE games SET manual_moves = ?1, quick_moves = ?2, finish_moves = ?3,
                 failed_quick = ?4, quick_streak = ?5, hint_moves = ?6, undo_moves = ?7
             WHERE id = ?8",
            params![
                count_to_column(assist.manual),
                count_to_column(assist.quick),
                count_to_column(assist.finish),
                count_to_column(assist.failed),
                count_to_column(assist.longest_streak),
                count_to_column(assist.hints),
                count_to_column(assist.undos),
                id.0
            ],
        )?;
        if changed == 0 {
            return Err(Fault::invalid(format!("no game with id {}", id.0)));
        }
        tx.commit()?;
        Ok(())
    }

    fn write_proof(&mut self, id: GameId, proof: Proof) -> Result<(), Fault> {
        let tx = self.conn.transaction()?;
        let changed = tx.execute(
            "UPDATE games SET proof = ?1 WHERE id = ?2",
            params![proof_to_column(proof), id.0],
        )?;
        if changed == 0 {
            return Err(Fault::invalid(format!("no game with id {}", id.0)));
        }
        tx.commit()?;
        Ok(())
    }

    fn soft_delete_history(&mut self) -> Result<(), Fault> {
        let tx = self.conn.transaction()?;
        tx.execute("UPDATE games SET is_deleted = 1", [])?;
        tx.commit()?;
        Ok(())
    }
}

impl Storage for SqliteStorage {
    fn damaged_database_set_aside(&self) -> bool {
        self.quarantined.is_some()
    }

    fn load_settings(&self) -> Result<Option<Settings>, StorageError> {
        Ok(self.read_settings()?)
    }

    fn save_settings(&mut self, settings: &Settings) -> Result<(), StorageError> {
        Ok(self.write_settings(settings)?)
    }

    fn load_game(&self) -> Result<Option<SavedGame>, StorageError> {
        Ok(self.read_game()?)
    }

    fn save_game(&mut self, game: &SavedGame) -> Result<(), StorageError> {
        Ok(self.write_game(game)?)
    }

    fn clear_game(&mut self) -> Result<(), StorageError> {
        Ok(self.remove_game()?)
    }

    fn start_game(
        &mut self,
        variant: Variant,
        seed: u64,
        options: GameOptions,
        undo_allowed: bool,
    ) -> Result<GameId, StorageError> {
        Ok(self.insert_game(variant, seed, options.for_variant(variant), undo_allowed)?)
    }

    fn finish_game(
        &mut self,
        id: GameId,
        outcome: Outcome,
        elapsed_ms: u64,
        moves: u32,
    ) -> Result<(), StorageError> {
        Ok(self.close_game(id, outcome, elapsed_ms, moves)?)
    }

    fn record_restart(&mut self, id: GameId) -> Result<(), StorageError> {
        Ok(self.bump_restarts(id)?)
    }

    fn record_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), StorageError> {
        Ok(self.write_assist(id, assist)?)
    }

    fn record_proof(&mut self, id: GameId, proof: Proof) -> Result<(), StorageError> {
        Ok(self.write_proof(id, proof)?)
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
        Ok(self.soft_delete_history()?)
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
