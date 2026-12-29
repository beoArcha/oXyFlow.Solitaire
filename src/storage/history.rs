//! The game history: every dealt seed with its variant, times and outcome.

use std::sync::LazyLock;

use oxysol_core::{GameOptions, Variant};
use oxysol_tui::{AssistCounters, GameCounters, GameId, GameRecord, Outcome, Proof};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};

use super::convert::{
    count_from_column, count_to_column, legacy_variant_column, millis_from_column,
    millis_to_column, now_millis, options_from_column, options_to_column, outcome_from_column,
    outcome_to_column, proof_from_column, proof_to_column, seed_from_column, seed_to_column,
    variant_from_column, variant_to_column,
};
use super::error::Fault;
use super::schema::names::{
    COL_ELAPSED_MS, COL_FAILED_QUICK, COL_FINISH_MOVES, COL_FINISHED_AT, COL_HINT_MOVES, COL_ID,
    COL_IS_DELETED, COL_MANUAL_MOVES, COL_MOVES, COL_OPTIONS, COL_OUTCOME, COL_PROOF,
    COL_QUICK_MOVES, COL_QUICK_STREAK, COL_RESTARTS, COL_SEED, COL_STARTED_AT, COL_UNDO_ALLOWED,
    COL_UNDO_MOVES, COL_VARIANT, TABLE_GAMES,
};

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;

const ASSIST_COLUMN_COUNT: usize = 7;

static GAME_COUNTERS_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT {COL_RESTARTS}, {COL_MANUAL_MOVES}, {COL_QUICK_MOVES}, {COL_FINISH_MOVES}, \
                {COL_FAILED_QUICK}, {COL_QUICK_STREAK}, {COL_HINT_MOVES}, {COL_UNDO_MOVES} \
         FROM {TABLE_GAMES} WHERE {COL_ID} = ?1 AND {COL_IS_DELETED} = 0"
    )
});

static BEST_WIN_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT MIN({COL_ELAPSED_MS}), MIN({COL_MOVES}) FROM {TABLE_GAMES} \
         WHERE {COL_IS_DELETED} = 0 AND {COL_VARIANT} IN (?1, ?5) AND {COL_UNDO_ALLOWED} = ?2 \
           AND {COL_OUTCOME} = ?3 AND {COL_ID} != ?4"
    )
});

static READ_ALL_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT {COL_ID}, {COL_VARIANT}, {COL_SEED}, {COL_STARTED_AT}, {COL_FINISHED_AT}, \
                {COL_OUTCOME}, {COL_ELAPSED_MS}, {COL_MOVES}, {COL_UNDO_ALLOWED}, {COL_PROOF}, \
                {COL_OPTIONS}, {COL_RESTARTS}, {COL_MANUAL_MOVES}, {COL_QUICK_MOVES}, \
                {COL_FINISH_MOVES}, {COL_FAILED_QUICK}, {COL_QUICK_STREAK}, {COL_HINT_MOVES}, \
                {COL_UNDO_MOVES} \
         FROM {TABLE_GAMES} WHERE {COL_IS_DELETED} = 0 ORDER BY {COL_ID}"
    )
});

static INSERT_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "INSERT INTO {TABLE_GAMES} ({COL_VARIANT}, {COL_SEED}, {COL_STARTED_AT}, \
             {COL_UNDO_ALLOWED}, {COL_OPTIONS}) \
         VALUES (?1, ?2, ?3, ?4, ?5)"
    )
});

static CLOSE_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "UPDATE {TABLE_GAMES} SET {COL_OUTCOME} = ?1, {COL_FINISHED_AT} = ?2, \
             {COL_ELAPSED_MS} = ?3, {COL_MOVES} = ?4, {COL_IS_DELETED} = 0 \
         WHERE {COL_ID} = ?5"
    )
});

static BUMP_RESTARTS_SQL: LazyLock<String> = LazyLock::new(|| {
    format!("UPDATE {TABLE_GAMES} SET {COL_RESTARTS} = {COL_RESTARTS} + 1 WHERE {COL_ID} = ?1")
});

static WRITE_ASSIST_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "UPDATE {TABLE_GAMES} SET {COL_MANUAL_MOVES} = ?1, {COL_QUICK_MOVES} = ?2, \
             {COL_FINISH_MOVES} = ?3, {COL_FAILED_QUICK} = ?4, {COL_QUICK_STREAK} = ?5, \
             {COL_HINT_MOVES} = ?6, {COL_UNDO_MOVES} = ?7 \
         WHERE {COL_ID} = ?8"
    )
});

static WRITE_PROOF_SQL: LazyLock<String> =
    LazyLock::new(|| format!("UPDATE {TABLE_GAMES} SET {COL_PROOF} = ?1 WHERE {COL_ID} = ?2"));

static SOFT_DELETE_SQL: LazyLock<String> =
    LazyLock::new(|| format!("UPDATE {TABLE_GAMES} SET {COL_IS_DELETED} = 1"));

struct RawRow {
    id: i64,
    variant: String,
    seed: i64,
    started_at: i64,
    finished_at: Option<i64>,
    outcome: Option<String>,
    elapsed_ms: Option<i64>,
    moves: Option<i64>,
    undo_allowed: i64,
    proof: Option<String>,
    options: String,
    restarts: i64,
    assist: [i64; ASSIST_COLUMN_COUNT],
}

fn read_assist_columns(
    row: &Row<'_>,
    start: usize,
) -> rusqlite::Result<[i64; ASSIST_COLUMN_COUNT]> {
    let mut values = [0_i64; ASSIST_COLUMN_COUNT];
    for (offset, slot) in values.iter_mut().enumerate() {
        *slot = row.get(start + offset)?;
    }
    Ok(values)
}

fn counters_from_columns(
    restarts: i64,
    assist: [i64; ASSIST_COLUMN_COUNT],
) -> Result<GameCounters, Fault> {
    Ok(GameCounters {
        restarts: count_from_column(restarts)?,
        assist: AssistCounters {
            manual: count_from_column(assist[0])?,
            quick: count_from_column(assist[1])?,
            finish: count_from_column(assist[2])?,
            failed: count_from_column(assist[3])?,
            longest_streak: count_from_column(assist[4])?,
            hints: count_from_column(assist[5])?,
            undos: count_from_column(assist[6])?,
        },
    })
}

impl RawRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            variant: row.get(1)?,
            seed: row.get(2)?,
            started_at: row.get(3)?,
            finished_at: row.get(4)?,
            outcome: row.get(5)?,
            elapsed_ms: row.get(6)?,
            moves: row.get(7)?,
            undo_allowed: row.get(8)?,
            proof: row.get(9)?,
            options: row.get(10)?,
            restarts: row.get(11)?,
            assist: read_assist_columns(row, 12)?,
        })
    }

    fn into_record(self) -> Result<GameRecord, Fault> {
        Ok(GameRecord {
            id: GameId(self.id),
            variant: variant_from_column(&self.variant)?,
            seed: seed_from_column(self.seed),
            started_at_ms: self.started_at,
            finished_at_ms: self.finished_at,
            outcome: self
                .outcome
                .as_deref()
                .map(outcome_from_column)
                .transpose()?,
            elapsed_ms: self.elapsed_ms.map(millis_from_column).transpose()?,
            moves: self.moves.map(count_from_column).transpose()?,
            options: options_from_column(&self.options)?,
            undo_allowed: self.undo_allowed != 0,
            proof: self.proof.as_deref().map(proof_from_column).transpose()?,
            counters: counters_from_columns(self.restarts, self.assist)?,
        })
    }
}

pub(super) fn game_counters(conn: &Connection, id: GameId) -> Result<Option<GameCounters>, Fault> {
    let row: Option<(i64, [i64; ASSIST_COLUMN_COUNT])> = conn
        .query_row(&GAME_COUNTERS_SQL, params![id.0], |row| {
            Ok((row.get(0)?, read_assist_columns(row, 1)?))
        })
        .optional()?;
    let Some((restarts, assist)) = row else {
        return Ok(None);
    };
    Ok(Some(counters_from_columns(restarts, assist)?))
}

pub(super) fn best_win(
    conn: &Connection,
    variant: Variant,
    undo_allowed: bool,
    exclude_id: GameId,
) -> Result<(Option<u64>, Option<u32>), Fault> {
    let (elapsed_ms, moves): (Option<i64>, Option<i64>) = conn.query_row(
        &BEST_WIN_SQL,
        params![
            variant_to_column(variant)?,
            i64::from(undo_allowed),
            outcome_to_column(Outcome::Won),
            exclude_id.0,
            legacy_variant_column(variant)
        ],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok((
        elapsed_ms.map(millis_from_column).transpose()?,
        moves.map(count_from_column).transpose()?,
    ))
}

pub(super) fn read_all(conn: &Connection) -> Result<Vec<GameRecord>, Fault> {
    let mut statement = conn.prepare(&READ_ALL_SQL)?;
    let rows = statement.query_map([], RawRow::read)?;
    let mut records = Vec::new();
    for row in rows {
        records.push(row?.into_record()?);
    }
    Ok(records)
}

pub(super) fn insert(
    conn: &mut Connection,
    variant: Variant,
    seed: u64,
    options: GameOptions,
    undo_allowed: bool,
) -> Result<GameId, Fault> {
    let variant = variant_to_column(variant)?;
    let options = options_to_column(options)?;
    let tx = conn.transaction()?;
    tx.execute(
        &INSERT_SQL,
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

pub(super) fn close(
    conn: &mut Connection,
    id: GameId,
    outcome: Outcome,
    elapsed_ms: u64,
    moves: u32,
) -> Result<(), Fault> {
    update_by_id(conn, id, |tx| {
        tx.execute(
            &CLOSE_SQL,
            params![
                outcome_to_column(outcome),
                now_millis(),
                millis_to_column(elapsed_ms),
                count_to_column(moves),
                id.0
            ],
        )
    })
}

pub(super) fn bump_restarts(conn: &mut Connection, id: GameId) -> Result<(), Fault> {
    update_by_id(conn, id, |tx| tx.execute(&BUMP_RESTARTS_SQL, params![id.0]))
}

pub(super) fn write_assist(
    conn: &mut Connection,
    id: GameId,
    assist: AssistCounters,
) -> Result<(), Fault> {
    update_by_id(conn, id, |tx| {
        tx.execute(
            &WRITE_ASSIST_SQL,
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
        )
    })
}

pub(super) fn write_proof(conn: &mut Connection, id: GameId, proof: Proof) -> Result<(), Fault> {
    update_by_id(conn, id, |tx| {
        tx.execute(&WRITE_PROOF_SQL, params![proof_to_column(proof), id.0])
    })
}

fn update_by_id(
    conn: &mut Connection,
    id: GameId,
    update: impl FnOnce(&Transaction<'_>) -> Result<usize, rusqlite::Error>,
) -> Result<(), Fault> {
    let tx = conn.transaction()?;
    let changed = update(&tx)?;
    if changed == 0 {
        return Err(Fault::invalid(format!("no game with id {}", id.0)));
    }
    tx.commit()?;
    Ok(())
}

pub(super) fn soft_delete_history(conn: &mut Connection) -> Result<(), Fault> {
    let tx = conn.transaction()?;
    tx.execute(&SOFT_DELETE_SQL, [])?;
    tx.commit()?;
    Ok(())
}
