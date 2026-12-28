//! The game history: every dealt seed with its variant, times and outcome (R-18).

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

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;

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
    restarts: i64,
    assist: [i64; 7],
    options: String,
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
            restarts: row.get(10)?,
            assist: [
                row.get(11)?,
                row.get(12)?,
                row.get(13)?,
                row.get(14)?,
                row.get(15)?,
                row.get(17)?,
                row.get(18)?,
            ],
            options: row.get(16)?,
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
            counters: GameCounters {
                restarts: count_from_column(self.restarts)?,
                assist: AssistCounters {
                    manual: count_from_column(self.assist[0])?,
                    quick: count_from_column(self.assist[1])?,
                    finish: count_from_column(self.assist[2])?,
                    failed: count_from_column(self.assist[3])?,
                    longest_streak: count_from_column(self.assist[4])?,
                    hints: count_from_column(self.assist[5])?,
                    undos: count_from_column(self.assist[6])?,
                },
            },
        })
    }
}

pub(super) fn game_counters(conn: &Connection, id: GameId) -> Result<Option<GameCounters>, Fault> {
    let row: Option<[i64; 8]> = conn
        .query_row(
            "SELECT restarts, manual_moves, quick_moves, finish_moves, failed_quick,
                    quick_streak, hint_moves, undo_moves
             FROM games WHERE id = ?1 AND is_deleted = 0",
            params![id.0],
            |row| {
                Ok([
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                ])
            },
        )
        .optional()?;
    let Some(values) = row else {
        return Ok(None);
    };
    Ok(Some(GameCounters {
        restarts: count_from_column(values[0])?,
        assist: AssistCounters {
            manual: count_from_column(values[1])?,
            quick: count_from_column(values[2])?,
            finish: count_from_column(values[3])?,
            failed: count_from_column(values[4])?,
            longest_streak: count_from_column(values[5])?,
            hints: count_from_column(values[6])?,
            undos: count_from_column(values[7])?,
        },
    }))
}

pub(super) fn best_win(
    conn: &Connection,
    variant: Variant,
    undo_allowed: bool,
    exclude_id: GameId,
) -> Result<(Option<u64>, Option<u32>), Fault> {
    let (elapsed_ms, moves): (Option<i64>, Option<i64>) = conn.query_row(
        "SELECT MIN(elapsed_ms), MIN(moves) FROM games
         WHERE is_deleted = 0 AND variant IN (?1, ?5) AND undo_allowed = ?2 AND outcome = ?3
           AND id != ?4",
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
    let mut statement = conn.prepare(
        "SELECT id, variant, seed, started_at, finished_at, outcome, elapsed_ms, moves, undo_allowed,
                proof, restarts, manual_moves, quick_moves, finish_moves, failed_quick, quick_streak,
                options, hint_moves, undo_moves
         FROM games WHERE is_deleted = 0 ORDER BY id",
    )?;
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

pub(super) fn close(
    conn: &mut Connection,
    id: GameId,
    outcome: Outcome,
    elapsed_ms: u64,
    moves: u32,
) -> Result<(), Fault> {
    update_by_id(conn, id, |tx| {
        tx.execute(
            "UPDATE games SET outcome = ?1, finished_at = ?2, elapsed_ms = ?3, moves = ?4, is_deleted = 0
             WHERE id = ?5",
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
    update_by_id(conn, id, |tx| {
        tx.execute(
            "UPDATE games SET restarts = restarts + 1 WHERE id = ?1",
            params![id.0],
        )
    })
}

pub(super) fn write_assist(
    conn: &mut Connection,
    id: GameId,
    assist: AssistCounters,
) -> Result<(), Fault> {
    update_by_id(conn, id, |tx| {
        tx.execute(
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
        )
    })
}

pub(super) fn write_proof(conn: &mut Connection, id: GameId, proof: Proof) -> Result<(), Fault> {
    update_by_id(conn, id, |tx| {
        tx.execute(
            "UPDATE games SET proof = ?1 WHERE id = ?2",
            params![proof_to_column(proof), id.0],
        )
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
    tx.execute("UPDATE games SET is_deleted = 1", [])?;
    tx.commit()?;
    Ok(())
}
