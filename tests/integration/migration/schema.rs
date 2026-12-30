//! Old database versions written from one list of steps: a database of version `n` is the released
//! version 1 with the steps up to `n` applied.

use std::sync::OnceLock;

use rusqlite::Connection;

use crate::support::home::TempHome;

/// The first released schema, with three games (a won, an abandoned and an open one), a settings
/// row from the time before `guide_panel`, and the active saved game of the won one.
const VERSION_ONE: &str = "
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
        elapsed_ms INTEGER
    );
    CREATE TABLE saved_game (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        game_id INTEGER NOT NULL,
        record TEXT NOT NULL,
        elapsed_ms INTEGER NOT NULL,
        app_version TEXT NOT NULL
    );
    INSERT INTO settings (id, json) VALUES (1, '{\"theme\":\"light\",\"volume\":30}');
    INSERT INTO games (variant, seed, started_at, finished_at, outcome, elapsed_ms)
        VALUES ('{\"klondike\":\"one\"}', 7, 1700000000000, 1700000090000, 'won', 90000);
    INSERT INTO games (variant, seed, started_at, finished_at, outcome, elapsed_ms)
        VALUES ('\"free_cell\"', 8, 1700001000000, 1700001005000, 'abandoned', 5000);
    INSERT INTO games (variant, seed, started_at)
        VALUES ('\"free_cell\"', 9, 1700002000000);
    INSERT INTO saved_game (id, game_id, record, elapsed_ms, app_version)
        VALUES (1, 1, '{\"variant\":{\"klondike\":\"one\"},\"seed\":7,\"moves\":[],\"cursor\":0}', 4000, '0.6.0');
    PRAGMA user_version = 1;
";

/// The migrations after version 1, in order: the statements of one version and its stamp.
const STEPS: [&str; 10] = [
    "
    ALTER TABLE games ADD COLUMN moves INTEGER;
    ALTER TABLE games ADD COLUMN undo_allowed INTEGER NOT NULL DEFAULT 1;
    PRAGMA user_version = 2;
",
    "
    ALTER TABLE games ADD COLUMN proof TEXT;
    INSERT INTO games (variant, seed, started_at, undo_allowed, proof)
        VALUES ('\"free_cell\"', 12, 1700003000000, 0, 'winnable');
    PRAGMA user_version = 3;
",
    "
    ALTER TABLE games ADD COLUMN restarts INTEGER NOT NULL DEFAULT 0;
    UPDATE games SET restarts = 2 WHERE id = 4;
    PRAGMA user_version = 4;
",
    "
    ALTER TABLE games ADD COLUMN manual_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN quick_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN finish_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN failed_quick INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN quick_streak INTEGER NOT NULL DEFAULT 0;
    PRAGMA user_version = 5;
",
    "
    ALTER TABLE games ADD COLUMN options TEXT NOT NULL DEFAULT '{}';
    PRAGMA user_version = 6;
",
    "
    ALTER TABLE games ADD COLUMN is_deleted INTEGER NOT NULL DEFAULT 0;
    PRAGMA user_version = 7;
",
    "
    CREATE TABLE IF NOT EXISTS counters (
        key TEXT PRIMARY KEY,
        value INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS achievements (
        id TEXT PRIMARY KEY,
        earned_at INTEGER NOT NULL
    );
    PRAGMA user_version = 8;
",
    "
    ALTER TABLE games ADD COLUMN hint_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN undo_moves INTEGER NOT NULL DEFAULT 0;
    PRAGMA user_version = 9;
",
    "
    -- Schema bump for the Monte Carlo family stored variant.
    PRAGMA user_version = 10;
",
    "
    -- Schema bump for the Nestor stored variant.
    PRAGMA user_version = 11;
",
];

/// A temporary home whose database holds the released schema of `version`, its rows included.
/// The version 1 file is written once for the whole test binary and copied from there.
pub fn database_at(version: u32) -> TempHome {
    let home = TempHome::new();
    std::fs::write(home.database_file(), version_one_file())
        .expect("the version 1 database is written");
    let conn = home.connect();
    let steps = usize::try_from(version).expect("a schema version fits a usize");
    for step in STEPS.iter().take(steps - 1) {
        conn.execute_batch(step).expect("a schema step applies");
    }
    drop(conn);
    home
}

fn version_one_file() -> &'static Vec<u8> {
    static FILE: OnceLock<Vec<u8>> = OnceLock::new();
    FILE.get_or_init(|| {
        let home = TempHome::new();
        let conn = Connection::open(home.database_file()).expect("a connection to the new file");
        conn.execute_batch(VERSION_ONE)
            .expect("the version 1 schema applies");
        drop(conn);
        std::fs::read(home.database_file()).expect("the version 1 file reads")
    })
}
