//! The database file itself: its schema stamp, a file from a newer version, a corrupt file, and a
//! location that cannot be written.

use std::error::Error;

use oxysol::paths::{AppPaths, DATABASE_FILE};
use oxysol::storage::{SqliteStorage, quarantine_path};
use oxysol_core::{DrawCount, GameOptions, Variant};
use oxysol_tui::{Settings, Storage, StorageError};

use crate::support::home::TempHome;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

#[test]
fn a_newer_schema_version_is_incompatible_and_left_untouched() {
    let home = TempHome::new();
    drop(home.open());
    let newer = SqliteStorage::supported_schema_version() + 1;
    {
        let conn = home.connect();
        assert!(conn.pragma_update(None, "user_version", newer).is_ok());
    }

    let result = SqliteStorage::open(home.paths());
    assert!(matches!(
        result,
        Err(StorageError::Incompatible { found, supported })
            if found == newer && supported == SqliteStorage::supported_schema_version()
    ));
    assert!(home.database_file().exists());
    assert!(!quarantine_path(&home.database_file()).exists());
}

#[test]
fn a_fresh_database_is_stamped_with_the_supported_version() {
    let home = TempHome::new();
    drop(home.open());
    drop(home.open());
    let conn = home.connect();
    let version: Result<u32, _> = conn.pragma_query_value(None, "user_version", |row| row.get(0));
    assert!(matches!(version, Ok(v) if v == SqliteStorage::supported_schema_version()));
}

#[test]
fn a_corrupt_file_is_set_aside_and_a_new_empty_database_opens() {
    let home = TempHome::new();
    let file = home.database_file();
    let garbage = b"this is certainly not a sqlite database file".repeat(40);
    assert!(std::fs::write(&file, &garbage).is_ok());

    let storage = SqliteStorage::open(home.paths()).expect("a new empty database opens");
    let quarantined = quarantine_path(&file);
    assert!(quarantined.ends_with(format!("{DATABASE_FILE}.corrupt")));
    assert!(matches!(std::fs::read(&quarantined), Ok(ref bytes) if *bytes == garbage));
    assert!(storage.damaged_database_set_aside());
    assert!(matches!(storage.load_settings(), Ok(None)));
    assert!(matches!(storage.load_game(), Ok(None)));
    assert!(matches!(storage.history(), Ok(ref rows) if rows.is_empty()));
}

#[test]
fn a_corrupt_file_replaces_an_older_quarantined_one() {
    let home = TempHome::new();
    let file = home.database_file();
    let quarantined = quarantine_path(&file);
    assert!(std::fs::write(&quarantined, b"the older corrupt database".repeat(20)).is_ok());

    let first = b"this is certainly not a sqlite database file".repeat(20);
    assert!(std::fs::write(&file, &first).is_ok());
    let storage = SqliteStorage::open(home.paths()).expect("a new empty database opens");
    assert!(matches!(std::fs::read(&quarantined), Ok(ref bytes) if *bytes == first));
    assert!(storage.damaged_database_set_aside());
    drop(storage);

    let second = b"nor is this one a database file".repeat(20);
    assert!(std::fs::write(&file, &second).is_ok());
    let again = SqliteStorage::open(home.paths()).expect("a new empty database opens");
    assert!(matches!(std::fs::read(&quarantined), Ok(ref bytes) if *bytes == second));
    assert!(again.damaged_database_set_aside());
    drop(again);

    let storage = home.open();
    assert!(matches!(storage.load_settings(), Ok(None)));
    assert!(matches!(storage.history(), Ok(ref rows) if rows.is_empty()));
}

#[test]
fn a_damaged_database_with_a_journal_still_opens_a_new_empty_database() {
    let home = TempHome::new();
    let file = home.database_file();
    let garbage = b"this is certainly not a sqlite database file".repeat(40);
    assert!(std::fs::write(&file, &garbage).is_ok());

    let journal = {
        let mut name = file.as_os_str().to_owned();
        name.push("-journal");
        std::path::PathBuf::from(name)
    };
    assert!(std::fs::write(&journal, b"journal data").is_ok());

    let storage = SqliteStorage::open(home.paths()).expect("a new empty database opens");
    let quarantined = quarantine_path(&file);

    assert!(quarantined.exists());
    assert!(matches!(std::fs::read(&quarantined), Ok(ref bytes) if *bytes == garbage));
    assert!(storage.damaged_database_set_aside());
    assert!(matches!(storage.load_settings(), Ok(None)));
}

#[test]
fn an_unwritable_location_is_an_io_error_with_a_source() {
    let home = TempHome::new();
    let blocker = home.dir().join("occupied");
    assert!(std::fs::write(&blocker, b"a file, not a directory").is_ok());
    let paths = AppPaths::in_dir(blocker.join("data"));

    let result = SqliteStorage::open(&paths);
    assert!(matches!(result, Err(StorageError::Io(_))));
    let error = result.expect_err("a location under a file cannot be opened");
    assert!(error.source().is_some());
}

#[test]
fn a_damaged_saved_game_is_corrupt_without_losing_the_rest() {
    let home = TempHome::new();
    let mut storage = home.open();
    let settings = Settings::default();
    assert!(storage.save_settings(&settings).is_ok());
    let id = storage
        .start_game(KLONDIKE, 5, GameOptions::DEFAULT, true)
        .expect("the game starts");
    drop(storage);
    {
        let conn = home.connect();
        let inserted = conn.execute(
            "INSERT INTO saved_game (id, game_id, record, elapsed_ms, app_version)
             VALUES (1, ?1, 'not json', 0, '0')",
            [id.0],
        );
        assert!(inserted.is_ok());
    }

    let storage = home.open();
    assert!(matches!(
        storage.load_game(),
        Err(StorageError::Corrupt { .. })
    ));
    assert!(matches!(storage.load_settings(), Ok(Some(ref s)) if *s == settings));
}
