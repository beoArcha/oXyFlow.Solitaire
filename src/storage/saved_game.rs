//! The one saved game row.

use oxysol_core::SessionRecord;
use oxysol_tui::{GameId, SavedGame};
use rusqlite::{OptionalExtension, params};

use super::SqliteStorage;
use super::convert::{millis_from_column, millis_to_column};
use super::error::Fault;

const APP_VERSION: &str = env!("OXYSOL_VERSION");

pub(super) fn read(storage: &SqliteStorage) -> Result<Option<SavedGame>, Fault> {
    let row: Option<(i64, String, i64, Option<i64>)> = storage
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
pub(super) fn write(storage: &mut SqliteStorage, game: &SavedGame) -> Result<(), Fault> {
    let record = serde_json::to_string(&game.record)?;
    let tx = storage.conn.transaction()?;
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

pub(super) fn remove(storage: &mut SqliteStorage) -> Result<(), Fault> {
    let tx = storage.conn.transaction()?;
    tx.execute("DELETE FROM saved_game WHERE id = 1", [])?;
    tx.commit()?;
    Ok(())
}
