//! Unfinished saved deals, one row per game variant, ordered by a monotonic save sequence so
//! the most recently played game can always be resumed first.

use std::sync::LazyLock;

use oxysol_core::{SessionRecord, Variant};
use oxysol_tui::{GameId, SavedGame, StorageError, StoredGame};
use rusqlite::{OptionalExtension, Row, params};

use super::SqliteStorage;
use super::convert::{
    millis_from_column, millis_to_column, variant_from_column, variant_to_column,
};
use super::error::Fault;
use super::schema::names::{
    COL_APP_VERSION, COL_ELAPSED_MS, COL_GAME_ID, COL_ID, COL_RECORD, COL_SAVED_SEQ,
    COL_UNDO_ALLOWED, COL_VARIANT, TABLE_GAMES, TABLE_SAVED_GAMES,
};

const APP_VERSION: &str = env!("OXYSOL_VERSION");

static READ_LATEST_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT s.{COL_VARIANT}, s.{COL_GAME_ID}, s.{COL_RECORD}, s.{COL_ELAPSED_MS}, g.{COL_UNDO_ALLOWED} \
         FROM {TABLE_SAVED_GAMES} s LEFT JOIN {TABLE_GAMES} g ON g.{COL_ID} = s.{COL_GAME_ID} \
         ORDER BY s.{COL_SAVED_SEQ} DESC LIMIT 1"
    )
});

static READ_BY_VARIANT_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT s.{COL_VARIANT}, s.{COL_GAME_ID}, s.{COL_RECORD}, s.{COL_ELAPSED_MS}, g.{COL_UNDO_ALLOWED} \
         FROM {TABLE_SAVED_GAMES} s LEFT JOIN {TABLE_GAMES} g ON g.{COL_ID} = s.{COL_GAME_ID} \
         WHERE s.{COL_VARIANT} = ?1"
    )
});

static READ_ALL_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT s.{COL_VARIANT}, s.{COL_GAME_ID}, s.{COL_RECORD}, s.{COL_ELAPSED_MS}, g.{COL_UNDO_ALLOWED} \
         FROM {TABLE_SAVED_GAMES} s LEFT JOIN {TABLE_GAMES} g ON g.{COL_ID} = s.{COL_GAME_ID} \
         ORDER BY s.{COL_SAVED_SEQ} DESC"
    )
});

static WRITE_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "INSERT INTO {TABLE_SAVED_GAMES} \
             ({COL_VARIANT}, {COL_GAME_ID}, {COL_RECORD}, {COL_ELAPSED_MS}, {COL_APP_VERSION}, {COL_SAVED_SEQ}) \
         VALUES (?1, ?2, ?3, ?4, ?5, (SELECT COALESCE(MAX({COL_SAVED_SEQ}), 0) + 1 FROM {TABLE_SAVED_GAMES})) \
         ON CONFLICT({COL_VARIANT}) DO UPDATE SET \
             {COL_GAME_ID} = excluded.{COL_GAME_ID}, \
             {COL_RECORD} = excluded.{COL_RECORD}, \
             {COL_ELAPSED_MS} = excluded.{COL_ELAPSED_MS}, \
             {COL_APP_VERSION} = excluded.{COL_APP_VERSION}, \
             {COL_SAVED_SEQ} = (SELECT COALESCE(MAX({COL_SAVED_SEQ}), 0) + 1 FROM {TABLE_SAVED_GAMES}) \
         WHERE excluded.{COL_GAME_ID} >= {TABLE_SAVED_GAMES}.{COL_GAME_ID}"
    )
});

static REMOVE_LATEST_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "DELETE FROM {TABLE_SAVED_GAMES} WHERE {COL_VARIANT} = \
         (SELECT {COL_VARIANT} FROM {TABLE_SAVED_GAMES} ORDER BY {COL_SAVED_SEQ} DESC LIMIT 1)"
    )
});

static REMOVE_BY_VARIANT_SQL: LazyLock<String> = LazyLock::new(|| {
    format!("DELETE FROM {TABLE_SAVED_GAMES} WHERE {COL_VARIANT} = ?1 AND {COL_GAME_ID} = ?2")
});

struct RawSaved {
    variant: String,
    game_id: i64,
    record: String,
    elapsed_ms: i64,
    undo_allowed: Option<i64>,
}

impl RawSaved {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            variant: row.get(0)?,
            game_id: row.get(1)?,
            record: row.get(2)?,
            elapsed_ms: row.get(3)?,
            undo_allowed: row.get(4)?,
        })
    }

    fn into_saved(self) -> Result<SavedGame, Fault> {
        let key_variant = variant_from_column(&self.variant)?;
        let record: SessionRecord = serde_json::from_str(&self.record)?;
        if record.variant != key_variant {
            return Err(Fault::invalid(format!(
                "saved game variant mismatch: key {key_variant:?}, record {:?}",
                record.variant
            )));
        }
        Ok(SavedGame {
            id: GameId(self.game_id),
            record,
            elapsed_ms: millis_from_column(self.elapsed_ms)?,
            undo_allowed: self.undo_allowed.is_none_or(|flag| flag != 0),
        })
    }

    fn into_stored(self) -> StoredGame {
        let variant = variant_from_column(&self.variant).ok();
        let id = GameId(self.game_id);
        let game = self.into_saved().map_err(StorageError::from);
        StoredGame { variant, id, game }
    }
}

pub(super) fn read_latest(storage: &SqliteStorage) -> Result<Option<SavedGame>, Fault> {
    let row = storage
        .conn
        .query_row(&READ_LATEST_SQL, [], RawSaved::read)
        .optional()?;
    row.map(RawSaved::into_saved).transpose()
}

pub(super) fn read_variant(
    storage: &SqliteStorage,
    variant: Variant,
) -> Result<Option<SavedGame>, Fault> {
    let key = variant_to_column(variant)?;
    let row = storage
        .conn
        .query_row(&READ_BY_VARIANT_SQL, params![key], RawSaved::read)
        .optional()?;
    row.map(RawSaved::into_saved).transpose()
}

pub(super) fn read_all(storage: &SqliteStorage) -> Result<Vec<StoredGame>, Fault> {
    let mut statement = storage.conn.prepare(&READ_ALL_SQL)?;
    let rows = statement.query_map([], RawSaved::read)?;
    let mut stored = Vec::new();
    for row in rows {
        stored.push(row?.into_stored());
    }
    Ok(stored)
}

/// The undo mode of a saved game is the one of its `games` row, written when the game was
/// dealt, so the saved record needs no column of its own.
pub(super) fn write(storage: &mut SqliteStorage, game: &SavedGame) -> Result<(), Fault> {
    let variant = variant_to_column(game.record.variant)?;
    let record = serde_json::to_string(&game.record)?;
    let tx = storage.conn.transaction()?;
    let changed = tx.execute(
        &WRITE_SQL,
        params![
            variant,
            game.id.0,
            record,
            millis_to_column(game.elapsed_ms),
            APP_VERSION
        ],
    )?;
    tx.commit()?;
    if changed == 0 {
        tracing::debug!(
            variant,
            id = game.id.0,
            "skipped saving older deal behind newer saved deal"
        );
    }
    Ok(())
}

pub(super) fn remove_latest(storage: &mut SqliteStorage) -> Result<(), Fault> {
    let tx = storage.conn.transaction()?;
    tx.execute(&REMOVE_LATEST_SQL, [])?;
    tx.commit()?;
    Ok(())
}

pub(super) fn remove_variant(
    storage: &mut SqliteStorage,
    variant: Variant,
    id: GameId,
) -> Result<(), Fault> {
    let key = variant_to_column(variant)?;
    let tx = storage.conn.transaction()?;
    tx.execute(&REMOVE_BY_VARIANT_SQL, params![key, id.0])?;
    tx.commit()?;
    Ok(())
}
