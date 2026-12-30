//! Opening the database file: directory creation, schema upgrade and quarantine of a corrupt file.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use super::error::Fault;
use super::schema::{migrate, supported_version, user_version_in_header};

/// Suffix appended to a corrupt database file when it is set aside.
const QUARANTINE_SUFFIX: &str = ".corrupt";

/// Where a corrupt database is moved to (`<name>.corrupt`) so that an empty one can take its place.
pub fn quarantine_path(database: &Path) -> PathBuf {
    suffixed(database, QUARANTINE_SUFFIX)
}

/// The endings of the files SQLite keeps beside a database and pairs with it by name.
const JOURNAL_SUFFIXES: [&str; 3] = ["-journal", "-wal", "-shm"];

pub(super) struct OpenedDatabase {
    pub conn: Connection,
    pub quarantined: Option<PathBuf>,
}

pub(super) fn open_database(database: &Path) -> Result<OpenedDatabase, Fault> {
    open_database_with(database, true)
}

pub(super) fn open_database_unsynced(database: &Path) -> Result<OpenedDatabase, Fault> {
    open_database_with(database, false)
}

fn open_database_with(database: &Path, durable: bool) -> Result<OpenedDatabase, Fault> {
    if let Some(found) = user_version_in_header(database) {
        let supported = supported_version();
        if found > supported {
            return Err(Fault::Incompatible { found, supported });
        }
    }
    if let Some(parent) = database.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match connect(database, durable) {
        Err(fault) if fault.is_corrupt_file() => quarantine_and_reopen(database, fault, durable),
        Ok(conn) => Ok(OpenedDatabase {
            conn,
            quarantined: None,
        }),
        Err(fault) => Err(fault),
    }
}

fn quarantine_and_reopen(
    database: &Path,
    fault: Fault,
    durable: bool,
) -> Result<OpenedDatabase, Fault> {
    tracing::warn!(
        error = &fault as &dyn std::error::Error,
        "the database file is damaged; it is set aside and a new empty one is opened"
    );
    let quarantine = quarantine_path(database);
    move_journal_files(database, &quarantine)?;
    std::fs::rename(database, &quarantine)?;
    let conn = connect(database, durable)?;
    Ok(OpenedDatabase {
        conn,
        quarantined: Some(quarantine),
    })
}

fn connect(database: &Path, durable: bool) -> Result<Connection, Fault> {
    let mut conn = Connection::open(database).map_err(|error| open_error(database, error))?;
    if !durable {
        conn.execute_batch("PRAGMA journal_mode = MEMORY; PRAGMA synchronous = OFF;")?;
    }
    migrate(&mut conn)?;
    Ok(conn)
}

fn open_error(database: &Path, error: rusqlite::Error) -> Fault {
    let name = crate::paths::file_name(database);
    let sanitized = match error {
        rusqlite::Error::SqliteFailure(failure, Some(message)) => rusqlite::Error::SqliteFailure(
            failure,
            Some(strip_open_path(database, &name, &message)),
        ),
        rusqlite::Error::InvalidPath(_) => rusqlite::Error::InvalidPath(PathBuf::from(name)),
        other => other,
    };
    Fault::Sqlite(sanitized)
}

fn strip_open_path(database: &Path, name: &str, message: &str) -> String {
    let full = database.to_string_lossy();
    let slash = full.replace('\\', "/");
    let backslash = full.replace('/', "\\");
    for candidate in [full.as_ref(), slash.as_str(), backslash.as_str()] {
        if message.contains(candidate) {
            return message.replace(candidate, name);
        }
    }
    if let Some(prefix) = message.strip_suffix(name)
        && let Some((head, _)) = prefix.rsplit_once(": ")
    {
        return format!("{head}: {name}");
    }
    message.to_owned()
}

/// Moves the journal files a damaged database may have left beside it to the set-aside name
/// (`<name>.corrupt-journal`, `-wal`, `-shm`), before the database file itself is renamed, so an
/// interruption never leaves an old journal beside a new database. The project uses SQLite's
/// default `delete` journal mode, which creates `<file>-journal`; a file from a WAL-mode database
/// can also leave `-wal` and `-shm`. A missing source file is normal; any other error is fatal.
/// An older set-aside journal that the new damage does not have is removed, because it belongs to
/// the older set-aside file that is being replaced.
fn move_journal_files(database: &Path, quarantine: &Path) -> Result<(), Fault> {
    for suffix in JOURNAL_SUFFIXES {
        let source = suffixed(database, suffix);
        let target = suffixed(quarantine, suffix);

        match std::fs::rename(&source, &target) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                remove_older_journal(&target);
            }
            Err(error) => return Err(Fault::Io(error)),
        }
    }
    Ok(())
}

fn suffixed(base: &Path, suffix: &str) -> PathBuf {
    let mut name = base.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn remove_older_journal(target: &Path) {
    if let Err(remove_error) = std::fs::remove_file(target)
        && remove_error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(
            error = &remove_error as &dyn std::error::Error,
            "an older set-aside journal could not be removed"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journals_move_beside_the_set_aside_file_and_an_older_one_goes() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let database = dir.path().join("oxysol.db");
        let quarantine = quarantine_path(&database);
        std::fs::write(suffixed(&database, "-journal"), b"last changes").expect("the journal");
        std::fs::write(suffixed(&quarantine, "-wal"), b"older damage").expect("an older journal");

        move_journal_files(&database, &quarantine).expect("the journals move");

        assert!(!suffixed(&database, "-journal").exists());
        assert_eq!(
            std::fs::read(dir.path().join("oxysol.db.corrupt-journal")).expect("the kept journal"),
            b"last changes"
        );
        assert!(!suffixed(&quarantine, "-wal").exists());
    }

    #[test]
    fn failed_open_keeps_sqlite_code_and_file_name_without_parent_folder() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let database = dir.path().join("oxysol.db");
        std::fs::create_dir(&database).expect("a directory blocking the database file");

        let err = match connect(&database, true) {
            Ok(_) => panic!("opening a directory as a database must fail"),
            Err(err) => err,
        };
        let storage_err = oxysol_tui::StorageError::from(err);
        let text = storage_err.to_string();
        let parent = dir.path().to_string_lossy();

        assert!(text.contains("oxysol.db"), "{text}");
        assert!(text.contains("Error code"), "{text}");
        assert!(
            !text.contains(parent.as_ref()),
            "parent folder leaked into error: {text}"
        );
    }
}
