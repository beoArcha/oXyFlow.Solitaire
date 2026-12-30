//! The schema as an ordered list of migrations. `PRAGMA user_version` holds how many were applied.

use std::io::Read;
use std::path::Path;

use rusqlite::Connection;

use super::error::Fault;

/// The magic text at the start of every SQLite database header.
const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";
/// The offset of `user_version` in the header, as a big-endian `i32`.
const USER_VERSION_OFFSET: usize = 60;
/// Byte width of the big-endian `i32` `user_version` header field.
const USER_VERSION_BYTES: usize = 4;
/// How many header bytes the version check reads: the magic and the version field.
const HEADER_BYTES: usize = USER_VERSION_OFFSET + USER_VERSION_BYTES;
/// SQLite pragma storing the applied migration count.
const PRAGMA_USER_VERSION: &str = "user_version";

/// Table and column names shared across storage queries; each name is defined once here.
pub(super) mod names {
    pub(in crate::storage) const TABLE_SETTINGS: &str = "settings";
    pub(in crate::storage) const TABLE_GAMES: &str = "games";
    pub(in crate::storage) const TABLE_SAVED_GAMES: &str = "saved_games";
    pub(in crate::storage) const TABLE_COUNTERS: &str = "counters";
    pub(in crate::storage) const TABLE_ACHIEVEMENTS: &str = "achievements";

    pub(in crate::storage) const COL_ID: &str = "id";
    pub(in crate::storage) const COL_JSON: &str = "json";
    pub(in crate::storage) const COL_VARIANT: &str = "variant";
    pub(in crate::storage) const COL_SEED: &str = "seed";
    pub(in crate::storage) const COL_STARTED_AT: &str = "started_at";
    pub(in crate::storage) const COL_FINISHED_AT: &str = "finished_at";
    pub(in crate::storage) const COL_OUTCOME: &str = "outcome";
    pub(in crate::storage) const COL_ELAPSED_MS: &str = "elapsed_ms";
    pub(in crate::storage) const COL_MOVES: &str = "moves";
    pub(in crate::storage) const COL_UNDO_ALLOWED: &str = "undo_allowed";
    pub(in crate::storage) const COL_PROOF: &str = "proof";
    pub(in crate::storage) const COL_RESTARTS: &str = "restarts";
    pub(in crate::storage) const COL_MANUAL_MOVES: &str = "manual_moves";
    pub(in crate::storage) const COL_QUICK_MOVES: &str = "quick_moves";
    pub(in crate::storage) const COL_FINISH_MOVES: &str = "finish_moves";
    pub(in crate::storage) const COL_FAILED_QUICK: &str = "failed_quick";
    pub(in crate::storage) const COL_QUICK_STREAK: &str = "quick_streak";
    pub(in crate::storage) const COL_OPTIONS: &str = "options";
    pub(in crate::storage) const COL_IS_DELETED: &str = "is_deleted";
    pub(in crate::storage) const COL_HINT_MOVES: &str = "hint_moves";
    pub(in crate::storage) const COL_UNDO_MOVES: &str = "undo_moves";
    pub(in crate::storage) const COL_GAME_ID: &str = "game_id";
    pub(in crate::storage) const COL_RECORD: &str = "record";
    pub(in crate::storage) const COL_APP_VERSION: &str = "app_version";
    pub(in crate::storage) const COL_SAVED_SEQ: &str = "saved_seq";
    pub(in crate::storage) const COL_KEY: &str = "key";
    pub(in crate::storage) const COL_VALUE: &str = "value";
    pub(in crate::storage) const COL_EARNED_AT: &str = "earned_at";
}

/// Forward-only migrations; the index plus one is the schema version they produce.
pub(super) const MIGRATIONS: &[&str] = &[
    "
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
",
    "
    ALTER TABLE games ADD COLUMN moves INTEGER;
    ALTER TABLE games ADD COLUMN undo_allowed INTEGER NOT NULL DEFAULT 1;
",
    "
    ALTER TABLE games ADD COLUMN proof TEXT;
",
    "
    ALTER TABLE games ADD COLUMN restarts INTEGER NOT NULL DEFAULT 0;
",
    "
    ALTER TABLE games ADD COLUMN manual_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN quick_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN finish_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN failed_quick INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN quick_streak INTEGER NOT NULL DEFAULT 0;
",
    "
    ALTER TABLE games ADD COLUMN options TEXT NOT NULL DEFAULT '{}';
",
    "
    ALTER TABLE games ADD COLUMN is_deleted INTEGER NOT NULL DEFAULT 0;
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
",
    "
    ALTER TABLE games ADD COLUMN hint_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN undo_moves INTEGER NOT NULL DEFAULT 0;
",
    "
    -- Schema bump for the Monte Carlo family stored variant.
",
    "
    -- Schema bump for the Nestor stored variant.
",
    "
    CREATE TABLE saved_games (
        variant TEXT PRIMARY KEY,
        game_id INTEGER NOT NULL,
        record TEXT NOT NULL,
        elapsed_ms INTEGER NOT NULL,
        app_version TEXT NOT NULL,
        saved_seq INTEGER NOT NULL
    );
    INSERT INTO saved_games (variant, game_id, record, elapsed_ms, app_version, saved_seq)
    SELECT
        COALESCE(
            CASE
                WHEN json_valid(s.record) THEN
                    CASE json_type(s.record, '$.variant')
                        WHEN 'text' THEN
                            CASE json_extract(s.record, '$.variant')
                                WHEN 'free_cell' THEN '{\"free_cell\":\"classic\"}'
                                ELSE json_quote(json_extract(s.record, '$.variant'))
                            END
                        WHEN 'object' THEN json_extract(s.record, '$.variant')
                    END
            END,
            (
                SELECT CASE
                    WHEN g.variant = '\"free_cell\"' THEN '{\"free_cell\":\"classic\"}'
                    ELSE g.variant
                END
                FROM games g
                WHERE g.id = s.game_id
            ),
            ''
        ),
        s.game_id,
        s.record,
        s.elapsed_ms,
        s.app_version,
        1
    FROM saved_game s;
    DROP TABLE saved_game;
",
];

/// The schema version this build writes.
pub(super) fn supported_version() -> u32 {
    u32::try_from(MIGRATIONS.len()).unwrap_or(u32::MAX)
}

/// The `user_version` in the header of the file at `file`, read as plain bytes without opening
/// the file as a database. Opening it with SQLite would recover a hot journal or a write-ahead
/// log and so rewrite or delete files before the version is even known. `None` when the file is
/// missing, too short, or not a SQLite database; the caller then follows the usual open path.
pub(super) fn user_version_in_header(file: &Path) -> Option<u32> {
    let mut header = [0u8; HEADER_BYTES];
    std::fs::File::open(file)
        .ok()?
        .read_exact(&mut header)
        .ok()?;
    if &header[..SQLITE_HEADER.len()] != SQLITE_HEADER {
        return None;
    }
    let version: [u8; USER_VERSION_BYTES] =
        header[USER_VERSION_OFFSET..HEADER_BYTES].try_into().ok()?;
    u32::try_from(i32::from_be_bytes(version)).ok()
}

/// Brings the database to the current schema in one transaction, or reports a newer one.
pub(super) fn migrate(conn: &mut Connection) -> Result<(), Fault> {
    let found: u32 = conn.pragma_query_value(None, PRAGMA_USER_VERSION, |row| row.get(0))?;
    let supported = supported_version();
    if found > supported {
        return Err(Fault::Incompatible { found, supported });
    }
    if found == supported {
        return Ok(());
    }
    let tx = conn.transaction()?;
    for migration in MIGRATIONS.iter().skip(found as usize) {
        tx.execute_batch(migration)?;
    }
    tx.pragma_update(None, PRAGMA_USER_VERSION, supported)?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
