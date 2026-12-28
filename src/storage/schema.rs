//! The schema as an ordered list of migrations. `PRAGMA user_version` holds how many were applied.

use std::io::Read;
use std::path::Path;

use rusqlite::Connection;

use super::error::Fault;

/// The magic text at the start of every SQLite database header.
const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";
/// The offset of `user_version` in the header, as a big-endian `i32`.
const USER_VERSION_OFFSET: usize = 60;
/// How many header bytes the version check reads: the magic and the version field.
const HEADER_BYTES: usize = USER_VERSION_OFFSET + 4;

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
    let version: [u8; 4] = header[USER_VERSION_OFFSET..HEADER_BYTES].try_into().ok()?;
    u32::try_from(i32::from_be_bytes(version)).ok()
}

/// Brings the database to the current schema in one transaction, or reports a newer one.
pub(super) fn migrate(conn: &mut Connection) -> Result<(), Fault> {
    let found: u32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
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
    tx.pragma_update(None, "user_version", supported)?;
    tx.commit()?;
    Ok(())
}
