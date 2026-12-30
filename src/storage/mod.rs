//! SQLite implementation of [`oxysol_tui::Storage`]: settings, the saved game and the game history
//! in one `oxysol.db` file. Every write runs in a transaction. Errors are returned to the TUI,
//! which decides how to react and logs them there; the one exception is a settings value this
//! build cannot read, logged once per key where its default takes its place.

mod convert;
mod counters;
mod error;
mod history;
mod open;
mod saved_game;
mod schema;
mod settings;
mod settings_merge;
mod settings_read;
mod sqlite;

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use oxysol_tui::StorageError;
use rusqlite::Connection;

use crate::paths::AppPaths;

pub use convert::now_millis;
pub use open::quarantine_path;
pub use oxysol_tui::GameRecord;
pub use settings::saved_locale_id;

/// The persistent storage behind one open database file.
#[derive(Debug)]
pub struct SqliteStorage {
    conn: Connection,
    /// The settings JSON this window last read or wrote, kept so a save changes only its own keys.
    kept_settings: RefCell<Option<serde_json::Value>>,
    /// The path a corrupt database was renamed to at open, if one was set aside.
    quarantined: Option<PathBuf>,
}

impl SqliteStorage {
    /// Opens `oxysol.db` in the data directory of `paths`, creating the directory and the schema.
    /// A corrupt file is renamed to `<file>.corrupt` and a new empty database is opened instead;
    /// `damaged_database_set_aside` answers yes.
    pub fn open(paths: &AppPaths) -> Result<Self, StorageError> {
        Self::open_file(&paths.database_file())
    }

    /// Opens the database at `file`. A file that is not a database is renamed to `<file>.corrupt`,
    /// a new empty database is opened at `file`, and the quarantined path is kept. Every other
    /// open error is returned as [`StorageError`].
    pub fn open_file(file: &Path) -> Result<Self, StorageError> {
        let opened = open::open_database(file)?;
        Ok(Self {
            conn: opened.conn,
            kept_settings: RefCell::new(None),
            quarantined: opened.quarantined,
        })
    }

    /// Opens the database at `file` with an in-memory journal and `synchronous = OFF`, for
    /// non-durability tests only. Never called by the shipped binary.
    #[doc(hidden)]
    pub fn open_file_unsynced_for_tests(file: &Path) -> Result<Self, StorageError> {
        let opened = open::open_database_unsynced(file)?;
        Ok(Self {
            conn: opened.conn,
            kept_settings: RefCell::new(None),
            quarantined: opened.quarantined,
        })
    }

    /// The schema version this build reads and writes.
    pub fn supported_schema_version() -> u32 {
        schema::supported_version()
    }
}
