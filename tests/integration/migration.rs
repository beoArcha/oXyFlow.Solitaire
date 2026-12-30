//! Forward migration of the database: a file of version 1 to 8 opens as the current version and
//! keeps every row, its settings and its saved game; a migration that fails changes nothing.

use oxysol::storage::SqliteStorage;
use oxysol_core::achievements::{CounterChange, ids, keys};
use oxysol_core::{DrawCount, GameOptions, Session, StockPasses, Variant};
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{AssistCounters, GameId, Outcome, Proof, Storage, StorageError};

use self::schema::database_at;
use super::support::home::TempHome;

mod schema;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

fn stored_version(home: &TempHome) -> u32 {
    let conn = home.connect();
    conn.pragma_query_value(None, "user_version", |row| row.get(0))
        .expect("the schema version reads")
}

fn column_names(home: &TempHome) -> Vec<String> {
    let conn = home.connect();
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info('games')")
        .expect("the table description reads");
    let names = statement
        .query_map([], |row| row.get(0))
        .expect("the columns read");
    names
        .map(|name| name.expect("a column name reads"))
        .collect()
}

#[test]
fn a_version_one_database_keeps_its_rows_and_gains_the_new_columns() {
    let home = database_at(1);
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].variant, KLONDIKE);
    assert_eq!(rows[0].seed, 7);
    assert_eq!(rows[0].outcome, Some(Outcome::Won));
    assert_eq!(rows[0].elapsed_ms, Some(90_000));
    assert_eq!(rows[1].outcome, Some(Outcome::Abandoned));
    assert_eq!(rows[2].outcome, None);
    assert!(rows.iter().all(|row| row.moves.is_none()));
    assert!(rows.iter().all(|row| row.undo_allowed));
}

#[test]
fn the_settings_and_the_saved_game_of_a_version_one_file_survive_the_migration() {
    let home = database_at(1);
    let storage = home.open();
    let settings = storage
        .load_settings()
        .expect("the settings read")
        .expect("the settings row survives");
    assert_eq!(settings.theme, ThemeId::Light);
    assert_eq!(settings.audio.master, 30);
    let saved = storage
        .load_game()
        .expect("the saved game reads")
        .expect("the saved game row survives");
    assert_eq!(saved.id, GameId(1));
    assert_eq!(saved.elapsed_ms, 4_000);
    assert!(saved.undo_allowed);
    let session = Session::restore(saved.record).expect("the migrated record replays");
    assert_eq!(session.seed(), 7);
    assert_eq!(session.variant(), KLONDIKE);
    assert_eq!(
        stored_version(&home),
        SqliteStorage::supported_schema_version()
    );
}

#[test]
fn a_migration_that_fails_half_way_leaves_the_tables_and_the_version_as_they_were() {
    let home = database_at(4);
    {
        let conn = home.connect();
        let added = conn.execute_batch("ALTER TABLE games ADD COLUMN quick_streak INTEGER");
        assert!(added.is_ok());
    }

    let result = SqliteStorage::open(home.paths());
    assert!(matches!(result, Err(StorageError::Backend { .. })));
    assert_eq!(stored_version(&home), 4);
    let columns = column_names(&home);
    for half_applied in [
        "manual_moves",
        "quick_moves",
        "finish_moves",
        "failed_quick",
    ] {
        assert!(
            !columns.iter().any(|name| name == half_applied),
            "{half_applied} came from the migration that failed"
        );
    }
    assert!(columns.iter().any(|name| name == "quick_streak"));
    let conn = home.connect();
    let rows: i64 = conn
        .query_row("SELECT COUNT(*) FROM games", [], |row| row.get(0))
        .expect("the history rows count");
    assert_eq!(rows, 4);
}

#[test]
fn a_migrated_database_is_stamped_with_the_current_version_and_records_new_games() {
    let home = database_at(1);
    {
        let mut storage = home.open();
        let id = storage
            .start_game(KLONDIKE, 10, GameOptions::DEFAULT, false)
            .expect("the game starts");
        assert!(storage.finish_game(id, Outcome::Won, 61_000, 52).is_ok());
    }
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[3].moves, Some(52));
    assert!(!rows[3].undo_allowed);
    assert!(rows[0].undo_allowed);

    let version = stored_version(&home);
    assert_eq!(version, SqliteStorage::supported_schema_version());
    assert_eq!(SqliteStorage::supported_schema_version(), 12);
    assert!(rows.iter().all(|row| row.counters.restarts == 0));
    assert!(rows.iter().all(|row| row.proof.is_none()));
}

#[test]
fn a_version_two_database_gains_the_proof_column_and_keeps_its_rows() {
    let home = database_at(2);
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|row| row.proof.is_none()));
    assert_eq!(rows[0].seed, 7);
    assert_eq!(rows[0].outcome, Some(Outcome::Won));
}

#[test]
fn every_proof_value_survives_a_reopen() {
    let home = database_at(2);
    let proofs = [Proof::Winnable, Proof::Unwinnable, Proof::Unknown];
    {
        let mut storage = home.open();
        for (offset, proof) in proofs.into_iter().enumerate() {
            let seed = 11 + u64::try_from(offset).expect("a small offset");
            let id = storage
                .start_game(KLONDIKE, seed, GameOptions::DEFAULT, true)
                .expect("the game starts");
            assert!(storage.record_proof(id, proof).is_ok(), "{proof:?}");
        }
        assert!(storage.record_proof(GameId(999), Proof::Winnable).is_err());
    }
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    for (offset, proof) in proofs.into_iter().enumerate() {
        assert_eq!(rows[3 + offset].proof, Some(proof), "{proof:?}");
    }
    assert!(rows[..3].iter().all(|row| row.proof.is_none()));
}

#[test]
fn a_version_three_database_reads_its_old_rows_with_no_restarts() {
    let home = database_at(3);
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|row| row.counters.restarts == 0));
    assert_eq!(rows[3].proof, Some(Proof::Winnable));
    assert!(!rows[3].undo_allowed);

    let version = stored_version(&home);
    assert_eq!(version, SqliteStorage::supported_schema_version());
}

#[test]
fn a_restart_recorded_after_the_migration_survives_a_reopen() {
    let home = database_at(3);
    {
        let mut storage = home.open();
        let id = GameId(4);
        assert!(storage.record_restart(id).is_ok());
        assert!(storage.record_restart(id).is_ok());
        assert!(storage.record_restart(GameId(999)).is_err());
    }
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows[3].counters.restarts, 2);
    assert!(rows[..3].iter().all(|row| row.counters.restarts == 0));
}

#[test]
fn a_version_four_database_reads_its_old_rows_with_zero_assist_counters() {
    let home = database_at(4);
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert!(
        rows.iter()
            .all(|row| row.counters.assist == AssistCounters::default())
    );
    assert!(
        rows.iter()
            .all(|row| row.counters.assist.share_percent().is_none())
    );
    assert_eq!(rows[3].counters.restarts, 2);
}

#[test]
fn assist_counters_written_after_the_migration_survive_a_reopen() {
    let home = database_at(4);
    let assist = AssistCounters {
        manual: 9,
        quick: 41,
        finish: 12,
        failed: 3,
        longest_streak: 17,
        hints: 4,
        undos: 2,
    };
    let target = GameId(2);
    {
        let mut storage = home.open();
        assert!(storage.record_assist(target, assist).is_ok());
        assert!(storage.record_assist(GameId(999), assist).is_err());
    }
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    let target_row = rows.iter().find(|row| row.id == target);
    assert!(
        target_row
            .is_some_and(|row| row.counters.assist == assist && row.counters.assist.is_assisted())
    );
    assert!(
        rows.iter()
            .filter(|row| row.id != target)
            .all(|row| row.counters.assist == AssistCounters::default())
    );
    assert_eq!(rows[3].counters.restarts, 2);
}

#[test]
fn a_version_five_database_reads_its_old_rows_with_the_default_rules() {
    let home = database_at(5);
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|row| row.options == GameOptions::DEFAULT));
}

#[test]
fn the_options_of_a_game_survive_a_reopen_and_only_its_own_are_kept() {
    let home = database_at(5);
    let chosen = GameOptions {
        klondike_passes: StockPasses::Three,
        golf_wrap: true,
        ..GameOptions::DEFAULT
    };
    {
        let mut storage = home.open();
        assert!(storage.start_game(KLONDIKE, 12, chosen, true).is_ok());
    }
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    let last = rows.last().expect("the opened game is in the history");
    assert_eq!(last.seed, 12);
    assert_eq!(last.options, chosen.for_variant(KLONDIKE));
    assert!(!last.options.golf_wrap);
}

#[test]
fn a_version_six_database_gains_is_deleted_with_all_rows_visible_and_clearable() {
    let home = database_at(6);
    let mut storage = home.open();
    let before = storage.history().expect("the history reads");
    assert_eq!(before.len(), 4);
    assert!(storage.clear_history().is_ok());
    assert!(matches!(storage.history(), Ok(ref rows) if rows.is_empty()));
    let conn = home.connect();
    let counts: Result<(i64, i64), _> = conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(is_deleted), 0) FROM games",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    );
    assert!(matches!(counts, Ok((4, 4))));
}

#[test]
fn a_version_seven_database_starts_and_gains_counters_and_achievements_tables() {
    let home = database_at(7);
    {
        let mut storage = home.open();
        assert!(matches!(storage.counters(), Ok(ref c) if c.is_empty()));
        assert!(matches!(storage.earned_achievements(), Ok(ref a) if a.is_empty()));
        assert!(
            storage
                .apply_counters(&[CounterChange::add_one(keys::WINS)])
                .is_ok()
        );
        assert!(matches!(
            storage.record_achievement(ids::FIRST_WIN, 42_000),
            Ok(true)
        ));
    }
    let storage = home.open();
    assert!(matches!(
        storage.counters(),
        Ok(ref c) if c.get(keys::WINS) == 1
    ));
    assert!(matches!(
        storage.earned_achievements(),
        Ok(ref a) if a.len() == 1
            && a[0].id == ids::FIRST_WIN
            && a[0].earned_at_ms == 42_000
    ));
}

#[test]
fn a_version_eight_database_opens_as_current_version_with_zero_hint_and_undo_counts() {
    let home = database_at(8);
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert!(!rows.is_empty());
    assert!(
        rows.iter()
            .all(|row| row.counters.assist.hints == 0 && row.counters.assist.undos == 0)
    );
    assert_eq!(stored_version(&home), 12);
    assert_eq!(SqliteStorage::supported_schema_version(), 12);
}

#[test]
fn a_version_nine_database_migrates_to_version_twelve_and_keeps_its_rows() {
    let home = database_at(9);
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows.len(), 4);
    assert_eq!(stored_version(&home), 12);
    assert_eq!(SqliteStorage::supported_schema_version(), 12);
}

#[test]
fn a_version_ten_database_migrates_to_version_twelve_and_keeps_its_rows() {
    let home = database_at(10);
    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows.len(), 4);
    assert_eq!(stored_version(&home), 12);
    assert_eq!(SqliteStorage::supported_schema_version(), 12);
}

#[test]
fn a_version_eleven_database_with_a_save_migrates_to_saved_games() {
    let home = database_at(11);
    let storage = home.open();
    let saved = storage
        .load_saved_game(KLONDIKE)
        .expect("migrated Klondike loads")
        .expect("migrated Klondike exists");
    assert_eq!(saved.id, GameId(1));
    assert_eq!(saved.elapsed_ms, 4_000);
    assert_eq!(stored_version(&home), 12);
    let conn = home.connect();
    let old_exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'saved_game'",
            [],
            |row| row.get(0),
        )
        .expect("sqlite_master query");
    assert_eq!(old_exists, 0);
}

#[test]
fn a_version_eleven_database_without_a_save_migrates_to_empty_saved_games() {
    let home = database_at(11);
    {
        let conn = home.connect();
        conn.execute("DELETE FROM saved_game", [])
            .expect("remove old save");
    }
    let storage = home.open();
    assert!(matches!(storage.load_game(), Ok(None)));
    assert!(matches!(storage.saved_games(), Ok(ref rows) if rows.is_empty()));
    assert_eq!(stored_version(&home), 12);
}

#[test]
fn migrating_a_unit_variant_and_legacy_freecell_and_corrupt_record_from_v11() {
    let cases = [
        (
            r#"{"variant":"golf","seed":7,"moves":[],"cursor":0}"#,
            Some(Variant::Golf),
            true,
        ),
        (
            r#"{"variant":"free_cell","seed":7,"moves":[],"cursor":0}"#,
            Some(Variant::FreeCell(oxysol_core::FreeCellRules::Classic)),
            true,
        ),
        ("not json", Some(KLONDIKE), false),
    ];
    for (record, expected_variant, expected_ok) in cases {
        let home = database_at(11);
        {
            let conn = home.connect();
            conn.execute("UPDATE saved_game SET record = ?1 WHERE id = 1", [record])
                .expect("rewrite old save");
        }
        let storage = home.open();
        let all = storage.saved_games().expect("saved games list");
        assert_eq!(all.len(), 1, "{record}");
        assert_eq!(all[0].variant, expected_variant, "{record}");
        assert_eq!(all[0].game.is_ok(), expected_ok, "{record}");
    }
}
