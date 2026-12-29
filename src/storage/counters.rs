//! SQLite persistence for achievement counters and earned achievements.

use std::sync::LazyLock;

use oxysol_core::achievements::{CounterChange, CounterOp, Counters};
use oxysol_tui::storage::EarnedAchievement;
use rusqlite::{Connection, Transaction, params};

use super::error::Fault;
use super::schema::names::{
    COL_EARNED_AT, COL_ID, COL_KEY, COL_VALUE, TABLE_ACHIEVEMENTS, TABLE_COUNTERS,
};

static ADD_ONE_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "INSERT INTO {TABLE_COUNTERS} ({COL_KEY}, {COL_VALUE}) VALUES (?1, 1) \
         ON CONFLICT({COL_KEY}) DO UPDATE SET {COL_VALUE} = {TABLE_COUNTERS}.{COL_VALUE} + 1 \
         RETURNING {COL_VALUE}"
    )
});

static SET_ZERO_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "INSERT INTO {TABLE_COUNTERS} ({COL_KEY}, {COL_VALUE}) VALUES (?1, 0) \
         ON CONFLICT({COL_KEY}) DO UPDATE SET {COL_VALUE} = 0 \
         RETURNING {COL_VALUE}"
    )
});

static KEEP_MAX_OF_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "INSERT INTO {TABLE_COUNTERS} ({COL_KEY}, {COL_VALUE}) \
         VALUES (?1, COALESCE((SELECT {COL_VALUE} FROM {TABLE_COUNTERS} WHERE {COL_KEY} = ?2), 0)) \
         ON CONFLICT({COL_KEY}) DO UPDATE SET {COL_VALUE} = MAX({TABLE_COUNTERS}.{COL_VALUE}, excluded.{COL_VALUE}) \
         RETURNING {COL_VALUE}"
    )
});

static READ_COUNTERS_SQL: LazyLock<String> = LazyLock::new(|| {
    format!("SELECT {COL_KEY}, {COL_VALUE} FROM {TABLE_COUNTERS} ORDER BY {COL_KEY} ASC")
});

static READ_ACHIEVEMENTS_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT {COL_ID}, {COL_EARNED_AT} FROM {TABLE_ACHIEVEMENTS} ORDER BY {COL_EARNED_AT} ASC, {COL_ID} ASC"
    )
});

static RECORD_ACHIEVEMENT_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "INSERT OR IGNORE INTO {TABLE_ACHIEVEMENTS} ({COL_ID}, {COL_EARNED_AT}) VALUES (?1, ?2)"
    )
});

pub(super) fn apply(conn: &mut Connection, changes: &[CounterChange]) -> Result<Counters, Fault> {
    if changes.is_empty() {
        return Ok(Counters::new());
    }
    let tx = conn.transaction()?;
    let mut updated = Counters::new();
    for change in changes {
        let raw = apply_one(&tx, change)?;
        let value = counter_from_column(&change.key, raw)?;
        updated.set(change.key.clone(), value);
    }
    tx.commit()?;
    Ok(updated)
}

fn apply_one(tx: &Transaction<'_>, change: &CounterChange) -> Result<i64, Fault> {
    let raw = match &change.op {
        CounterOp::AddOne => tx.query_row(&ADD_ONE_SQL, params![&change.key], |row| row.get(0))?,
        CounterOp::SetZero => {
            tx.query_row(&SET_ZERO_SQL, params![&change.key], |row| row.get(0))?
        }
        CounterOp::KeepMaxOf(source) => {
            tx.query_row(&KEEP_MAX_OF_SQL, params![&change.key, source], |row| {
                row.get(0)
            })?
        }
    };
    Ok(raw)
}

pub(super) fn read_all(conn: &Connection) -> Result<Counters, Fault> {
    let mut stmt = conn.prepare(&READ_COUNTERS_SQL)?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    let mut counters = Counters::new();
    for row in rows {
        let (key, raw) = row?;
        let value = counter_from_column(&key, raw)?;
        counters.set(key, value);
    }
    Ok(counters)
}

pub(super) fn read_achievements(conn: &Connection) -> Result<Vec<EarnedAchievement>, Fault> {
    let mut stmt = conn.prepare(&READ_ACHIEVEMENTS_SQL)?;
    let rows = stmt.query_map([], |row| {
        Ok(EarnedAchievement {
            id: row.get(0)?,
            earned_at_ms: row.get(1)?,
        })
    })?;
    let mut earned = Vec::new();
    for row in rows {
        earned.push(row?);
    }
    Ok(earned)
}

pub(super) fn record_achievement(
    conn: &mut Connection,
    id: &str,
    earned_at_ms: i64,
) -> Result<bool, Fault> {
    let tx = conn.transaction()?;
    let changed = tx.execute(&RECORD_ACHIEVEMENT_SQL, params![id, earned_at_ms])?;
    tx.commit()?;
    Ok(changed > 0)
}

fn counter_from_column(key: &str, raw: i64) -> Result<u64, Fault> {
    u64::try_from(raw).map_err(|_| Fault::invalid(format!("negative counter `{key}` value {raw}")))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use oxysol_core::achievements::{CounterChange, check, ids, keys, won_key};
    use oxysol_core::{DrawCount, FreeCellRules, GameOptions, Variant};
    use oxysol_tui::storage::EarnedAchievement;
    use oxysol_tui::{Outcome, Storage, StorageError};
    use rusqlite::{Connection, params};

    use crate::storage::SqliteStorage;

    fn open(file: &Path) -> SqliteStorage {
        SqliteStorage::open_file(file).expect("open database")
    }

    #[test]
    fn two_storages_on_one_file_both_add_one_and_the_counter_is_two() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let file = dir.path().join("oxysol.db");
        let mut first = open(&file);
        let mut second = open(&file);

        let changes = [
            CounterChange::add_one(keys::WINS),
            CounterChange::add_one(keys::WIN_STREAK),
            CounterChange::keep_max_of(keys::BEST_WIN_STREAK, keys::WIN_STREAK),
        ];
        let after_first = first.apply_counters(&changes).expect("first apply");
        let after_second = second.apply_counters(&changes).expect("second apply");

        assert_eq!(after_first.get(keys::WINS), 1);
        assert_eq!(after_second.get(keys::WINS), 2);
        assert_eq!(after_second.get(keys::WIN_STREAK), 2);
        assert_eq!(after_second.get(keys::BEST_WIN_STREAK), 2);

        let loaded = open(&file).counters().expect("read counters");
        assert_eq!(loaded.get(keys::WINS), 2);
        assert_eq!(loaded.get(keys::WIN_STREAK), 2);
        assert_eq!(loaded.get(keys::BEST_WIN_STREAK), 2);
    }

    #[test]
    fn operations_return_changed_values_and_keep_max_across_reset() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let file = dir.path().join("oxysol.db");
        let mut storage = open(&file);

        assert!(storage.apply_counters(&[]).expect("empty apply").is_empty());
        let missing_source = storage
            .apply_counters(&[CounterChange::keep_max_of(
                keys::BEST_WIN_STREAK,
                keys::WIN_STREAK,
            )])
            .expect("missing source max");
        assert_eq!(missing_source.get(keys::BEST_WIN_STREAK), 0);

        let win = [
            CounterChange::add_one(keys::WINS),
            CounterChange::add_one(won_key(Variant::Klondike(DrawCount::One))),
            CounterChange::add_one(keys::WIN_STREAK),
            CounterChange::keep_max_of(keys::BEST_WIN_STREAK, keys::WIN_STREAK),
        ];
        storage.apply_counters(&win).expect("first win");
        let second = storage.apply_counters(&win).expect("second win");
        assert_eq!(second.get(keys::WINS), 2);
        assert_eq!(second.get("won.klondike_one"), 2);
        assert_eq!(second.get(keys::BEST_WIN_STREAK), 2);

        let reset = storage
            .apply_counters(&[CounterChange::set_zero(keys::WIN_STREAK)])
            .expect("reset streak");
        assert_eq!(reset.len(), 1);
        assert_eq!(reset.get(keys::WIN_STREAK), 0);

        let third = storage.apply_counters(&win).expect("third win");
        assert_eq!(third.get(keys::WIN_STREAK), 1);
        assert_eq!(third.get(keys::BEST_WIN_STREAK), 2);
    }

    #[test]
    fn an_achievement_recorded_twice_is_stored_once_with_its_first_timestamp() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let file = dir.path().join("oxysol.db");
        let mut storage = open(&file);

        assert!(
            storage
                .record_achievement(ids::FIRST_WIN, 1_700_000_000_000)
                .expect("first record")
        );
        assert!(
            !storage
                .record_achievement(ids::FIRST_WIN, 1_700_000_999_000)
                .expect("duplicate record")
        );
        assert!(
            storage
                .record_achievement(ids::FIRST_GAME, 1_699_000_000_000)
                .expect("earlier timestamp record")
        );

        let earned = open(&file)
            .earned_achievements()
            .expect("read achievements");
        assert_eq!(
            earned,
            vec![
                EarnedAchievement {
                    id: ids::FIRST_GAME.to_owned(),
                    earned_at_ms: 1_699_000_000_000,
                },
                EarnedAchievement {
                    id: ids::FIRST_WIN.to_owned(),
                    earned_at_ms: 1_700_000_000_000,
                },
            ]
        );
    }

    #[test]
    fn clearing_the_history_keeps_counters_and_achievements() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let file = dir.path().join("oxysol.db");
        let mut storage = open(&file);
        let id = storage
            .start_game(
                Variant::FreeCell(FreeCellRules::Classic),
                7,
                GameOptions::DEFAULT,
                true,
            )
            .expect("start game");
        storage
            .finish_game(id, Outcome::Won, 12_000, 52)
            .expect("finish game");
        storage
            .apply_counters(&[
                CounterChange::add_one(keys::GAMES_STARTED),
                CounterChange::add_one(keys::WINS),
            ])
            .expect("apply counters");
        storage
            .record_achievement(ids::FIRST_GAME, 1_000)
            .expect("record first_game");
        storage
            .record_achievement(ids::FIRST_WIN, 2_000)
            .expect("record first_win");

        storage.clear_history().expect("clear history");
        assert!(storage.history().expect("history").is_empty());

        let reopened = open(&file);
        assert!(reopened.history().expect("reopened history").is_empty());
        let counters = reopened.counters().expect("reopened counters");
        assert_eq!(counters.get(keys::GAMES_STARTED), 1);
        assert_eq!(counters.get(keys::WINS), 1);
        let earned = reopened
            .earned_achievements()
            .expect("reopened achievements");
        assert_eq!(earned.len(), 2);
        assert_eq!(earned[0].id, ids::FIRST_GAME);
        assert_eq!(earned[1].id, ids::FIRST_WIN);
    }

    #[test]
    fn unknown_keys_and_ids_from_a_newer_version_stay_and_are_ignored() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let file = dir.path().join("oxysol.db");
        let mut storage = open(&file);
        let conn = Connection::open(&file).expect("raw sqlite");
        conn.execute(
            "INSERT INTO counters (key, value) VALUES (?1, ?2)",
            params!["future_counter", 42],
        )
        .expect("insert unknown counter");
        conn.execute(
            "INSERT INTO achievements (id, earned_at) VALUES (?1, ?2)",
            params!["future_achievement", 9_999],
        )
        .expect("insert unknown achievement");

        storage
            .apply_counters(&[CounterChange::add_one(keys::GAMES_STARTED)])
            .expect("apply known counter");
        let counters = storage.counters().expect("read counters");
        assert_eq!(counters.get("future_counter"), 42);
        let earned_ids: BTreeSet<String> = storage
            .earned_achievements()
            .expect("read achievements")
            .into_iter()
            .map(|entry| entry.id)
            .collect();
        assert!(earned_ids.contains("future_achievement"));
        assert_eq!(check(&counters, &earned_ids), vec![ids::FIRST_GAME]);
    }

    #[test]
    fn negative_counter_value_reports_corrupt() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let file = dir.path().join("oxysol.db");
        let storage = open(&file);
        let conn = Connection::open(&file).expect("raw sqlite");
        conn.execute(
            "INSERT INTO counters (key, value) VALUES (?1, ?2)",
            params![keys::WINS, -1],
        )
        .expect("insert negative counter");

        assert!(matches!(
            storage.counters(),
            Err(StorageError::Corrupt { .. })
        ));
    }
}
