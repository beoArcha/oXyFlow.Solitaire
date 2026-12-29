//! The one saved game row.

use std::sync::LazyLock;

use oxysol_core::SessionRecord;
use oxysol_tui::{GameId, SavedGame};
use rusqlite::{OptionalExtension, params};

use super::SqliteStorage;
use super::convert::{millis_from_column, millis_to_column};
use super::error::Fault;
use super::schema::names::{
    COL_APP_VERSION, COL_ELAPSED_MS, COL_GAME_ID, COL_ID, COL_RECORD, COL_UNDO_ALLOWED,
    TABLE_GAMES, TABLE_SAVED_GAME,
};

const APP_VERSION: &str = env!("OXYSOL_VERSION");

static READ_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT s.{COL_GAME_ID}, s.{COL_RECORD}, s.{COL_ELAPSED_MS}, g.{COL_UNDO_ALLOWED} \
         FROM {TABLE_SAVED_GAME} s LEFT JOIN {TABLE_GAMES} g ON g.{COL_ID} = s.{COL_GAME_ID} \
         WHERE s.{COL_ID} = 1"
    )
});

static WRITE_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "INSERT OR REPLACE INTO {TABLE_SAVED_GAME} \
             ({COL_ID}, {COL_GAME_ID}, {COL_RECORD}, {COL_ELAPSED_MS}, {COL_APP_VERSION}) \
         VALUES (1, ?1, ?2, ?3, ?4)"
    )
});

static REMOVE_SQL: LazyLock<String> =
    LazyLock::new(|| format!("DELETE FROM {TABLE_SAVED_GAME} WHERE {COL_ID} = 1"));

pub(super) fn read(storage: &SqliteStorage) -> Result<Option<SavedGame>, Fault> {
    let row: Option<(i64, String, i64, Option<i64>)> = storage
        .conn
        .query_row(&READ_SQL, [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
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
        &WRITE_SQL,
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
    tx.execute(&REMOVE_SQL, [])?;
    tx.commit()?;
    Ok(())
}
