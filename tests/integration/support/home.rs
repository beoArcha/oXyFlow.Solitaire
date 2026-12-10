//! A temporary application home with its paths and its database.

use std::path::{Path, PathBuf};

use oxysol::paths::AppPaths;
use oxysol::storage::SqliteStorage;
use rusqlite::Connection;
use tempfile::TempDir;

/// A temporary application home, removed when the test ends. Nothing here returns early: a home
/// that cannot be made or opened fails the test that asked for it.
pub(crate) struct TempHome {
    dir: TempDir,
    paths: AppPaths,
}

impl TempHome {
    pub(crate) fn new() -> Self {
        let dir = tempfile::tempdir().expect("a temporary home");
        let paths = AppPaths::in_dir(dir.path());
        Self { dir, paths }
    }

    pub(crate) fn paths(&self) -> &AppPaths {
        &self.paths
    }

    pub(crate) fn dir(&self) -> &Path {
        self.dir.path()
    }

    pub(crate) fn database_file(&self) -> PathBuf {
        self.paths.database_file()
    }

    /// The database of this home, opened the way the application opens it.
    pub(crate) fn open(&self) -> SqliteStorage {
        SqliteStorage::open(&self.paths).expect("the database of the temporary home opens")
    }

    /// A second connection to the same file, for a test that changes a row behind the storage.
    pub(crate) fn connect(&self) -> Connection {
        Connection::open(self.database_file()).expect("a connection to the database file")
    }
}
