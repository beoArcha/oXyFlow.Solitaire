use oxysol_core::achievements::{ids, keys};
use oxysol_core::{DrawCount, GameOptions, Session, StockPasses, Variant};
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{GameId, Outcome, Proof, Storage};
use rusqlite::Connection;

use crate::storage::SqliteStorage;

/// Exact DDL shipped in v0.7.0 (`user_version = 8`) across all five tables.
const RELEASED_V0_7_0_SCHEMA: &str = "
    CREATE TABLE settings (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        json TEXT NOT NULL
    );
    CREATE TABLE games (
        id INTEGER PRIMARY KEY,
        variant TEXT NOT NULL,
        seed INTEGER NOT NULL,
        started_at INTEGER NOT NULL,
        finished_at INTEGER,
        outcome TEXT,
        elapsed_ms INTEGER,
        moves INTEGER,
        undo_allowed INTEGER NOT NULL DEFAULT 1,
        proof TEXT,
        restarts INTEGER NOT NULL DEFAULT 0,
        manual_moves INTEGER NOT NULL DEFAULT 0,
        quick_moves INTEGER NOT NULL DEFAULT 0,
        finish_moves INTEGER NOT NULL DEFAULT 0,
        failed_quick INTEGER NOT NULL DEFAULT 0,
        quick_streak INTEGER NOT NULL DEFAULT 0,
        options TEXT NOT NULL DEFAULT '{}',
        is_deleted INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE saved_game (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        game_id INTEGER NOT NULL,
        record TEXT NOT NULL,
        elapsed_ms INTEGER NOT NULL,
        app_version TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS counters (
        key TEXT PRIMARY KEY,
        value INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS achievements (
        id TEXT PRIMARY KEY,
        earned_at INTEGER NOT NULL
    );
    PRAGMA user_version = 8;
";

/// Exact delta shipped in v0.7.269 (`user_version = 9`).
const RELEASED_V0_7_269_DELTA: &str = "
    ALTER TABLE games ADD COLUMN hint_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN undo_moves INTEGER NOT NULL DEFAULT 0;
    PRAGMA user_version = 9;
";

fn populate_v0_7_rows(conn: &Connection, app_version: &str) {
    conn.execute_batch(&format!(
        "
        INSERT INTO settings (id, json) VALUES (
            1,
            '{{\"locale\":\"en-US\",\"theme\":\"light\",\"guide_panel\":false,\
               \"audio\":{{\"enabled\":true,\"master\":55}},\
               \"game_options\":{{\"klondike_passes\":\"three\"}}}}'
        );
        INSERT INTO games (
            variant, seed, started_at, finished_at, outcome, elapsed_ms, moves,
            undo_allowed, proof, restarts, manual_moves, quick_moves, finish_moves,
            failed_quick, quick_streak, options, is_deleted
        ) VALUES (
            '{{\"klondike\":\"one\"}}', 42, 1700000000000, 1700000060000, 'won', 60000, 52,
            1, 'winnable', 1, 40, 12, 0, 2, 5, '{{\"klondike_passes\":\"three\"}}', 0
        );
        INSERT INTO saved_game (id, game_id, record, elapsed_ms, app_version) VALUES (
            1, 1,
            '{{\"variant\":{{\"klondike\":\"one\"}},\"seed\":42,\"moves\":[],\"cursor\":0}}',
            15000, '{app_version}'
        );
        INSERT INTO counters (key, value) VALUES ('wins', 3);
        INSERT INTO achievements (id, earned_at) VALUES ('first_win', 1700000060000);
        "
    ))
    .expect("0.7 rows insert");
}

#[test]
fn a_v0_7_0_database_opens_with_all_tables_preserved() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let conn = Connection::open(&file).expect("create 0.7.0 db");
    conn.execute_batch(RELEASED_V0_7_0_SCHEMA)
        .expect("apply 0.7.0 schema");
    populate_v0_7_rows(&conn, "0.7.0");
    drop(conn);

    let storage = SqliteStorage::open_file(&file).expect("open 0.7.0 database");
    assert!(!storage.damaged_database_set_aside());

    let settings = storage
        .load_settings()
        .expect("load settings")
        .expect("settings present");
    assert_eq!(settings.theme, ThemeId::Light);
    assert!(!settings.guide_panel);
    assert_eq!(settings.audio.master, 55);
    assert_eq!(settings.game_options.klondike_passes, StockPasses::Three);

    let saved = storage
        .load_game()
        .expect("load saved game")
        .expect("saved game present");
    assert_eq!(saved.id, GameId(1));
    assert_eq!(saved.elapsed_ms, 15_000);
    assert!(saved.undo_allowed);
    let session = Session::restore(saved.record).expect("restore saved game");
    assert_eq!(session.seed(), 42);
    assert_eq!(session.variant(), Variant::Klondike(DrawCount::One));

    let rows = storage.history().expect("load history");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].outcome, Some(Outcome::Won));
    assert_eq!(rows[0].proof, Some(Proof::Winnable));
    assert_eq!(rows[0].counters.restarts, 1);
    assert_eq!(rows[0].counters.assist.manual, 40);
    assert_eq!(rows[0].counters.assist.hints, 0);
    assert_eq!(rows[0].counters.assist.undos, 0);
    assert_eq!(
        rows[0].options,
        GameOptions {
            klondike_passes: StockPasses::Three,
            ..GameOptions::DEFAULT
        }
    );

    let counters = storage.counters().expect("load counters");
    assert_eq!(counters.get(keys::WINS), 3);
    let earned = storage.earned_achievements().expect("load achievements");
    assert_eq!(earned.len(), 1);
    assert_eq!(earned[0].id, ids::FIRST_WIN);
    assert_eq!(earned[0].earned_at_ms, 1_700_000_060_000);
}

#[test]
fn a_v0_7_269_database_opens_and_preserves_hint_and_undo_counts() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let conn = Connection::open(&file).expect("create 0.7.269 db");
    conn.execute_batch(RELEASED_V0_7_0_SCHEMA)
        .expect("apply 0.7.0 schema");
    conn.execute_batch(RELEASED_V0_7_269_DELTA)
        .expect("apply 0.7.269 delta");
    populate_v0_7_rows(&conn, "0.7.269");
    conn.execute(
        "UPDATE games SET hint_moves = 4, undo_moves = 2 WHERE id = 1",
        [],
    )
    .expect("set 0.7.269 columns");
    drop(conn);

    let storage = SqliteStorage::open_file(&file).expect("open 0.7.269 database");
    let rows = storage.history().expect("load history");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].counters.assist.hints, 4);
    assert_eq!(rows[0].counters.assist.undos, 2);
}
