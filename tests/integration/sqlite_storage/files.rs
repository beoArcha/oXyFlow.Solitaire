//! The database file itself: its schema stamp, a file from a newer version, a corrupt file, and a
//! location that cannot be written.

use std::error::Error;

use oxysol::paths::{AppPaths, DATABASE_FILE};
use oxysol::storage::{SqliteStorage, quarantine_path, saved_locale_id};
use oxysol_core::{DrawCount, GameOptions, Variant};
use oxysol_tui::{Settings, Storage, StorageError};

use crate::support::home::TempHome;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

#[test]
fn a_newer_schema_version_is_incompatible_and_left_untouched() {
    let home = TempHome::new();
    {
        let mut storage = home.open();
        assert!(storage.save_settings(&Settings::default()).is_ok());
    }
    let newer = SqliteStorage::supported_schema_version() + 1;
    {
        let conn = home.connect();
        assert!(conn.pragma_update(None, "user_version", newer).is_ok());
    }
    let database = home.database_file();
    let mut watched = vec![database.clone(), quarantine_path(&database)];
    for suffix in ["-journal", "-wal", "-shm"] {
        let side = {
            let mut name = database.as_os_str().to_owned();
            name.push(suffix);
            std::path::PathBuf::from(name)
        };
        assert!(std::fs::write(&side, format!("sentinel{suffix}").as_bytes()).is_ok());
        watched.push(side);
    }
    assert!(std::fs::write(&watched[1], b"an older set-aside file").is_ok());
    let before: Vec<Vec<u8>> = watched
        .iter()
        .map(|path| std::fs::read(path).expect("the planted file reads"))
        .collect();
    let listing_before = directory_listing(home.dir());

    assert_eq!(saved_locale_id(&database), None);
    let result = SqliteStorage::open(home.paths());
    let error = result.expect_err("a newer schema version must be refused");
    let supported = SqliteStorage::supported_schema_version();
    assert!(
        matches!(
            &error,
            StorageError::Incompatible { found, supported: shown }
                if *found == newer && *shown == supported
        ),
        "{error}"
    );
    let reason = error.to_string();
    assert!(
        reason.contains(&newer.to_string()) && reason.contains(&supported.to_string()),
        "the caller gets the reason, with both versions: {reason}"
    );
    let after: Vec<Vec<u8>> = watched
        .iter()
        .map(|path| {
            std::fs::read(path).unwrap_or_else(|error| {
                panic!("{} is gone after the refused open: {error}", path.display())
            })
        })
        .collect();
    assert_eq!(after, before);
    assert_eq!(directory_listing(home.dir()), listing_before);
}

fn directory_listing(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("the temporary home lists")
        .map(|entry| {
            entry
                .expect("the directory entry reads")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn the_stored_variants_belong_to_the_pinned_schema_version() {
    const PINNED_SCHEMA: (u32, [&str; 26]) = (
        12,
        [
            r#"{"klondike":"one"}"#,
            r#"{"klondike":"three"}"#,
            r#"{"spider":"one"}"#,
            r#"{"spider":"two"}"#,
            r#"{"spider":"four"}"#,
            r#"{"free_cell":"classic"}"#,
            r#"{"free_cell":"bakers_game"}"#,
            r#"{"free_cell":"eight_off"}"#,
            r#"{"free_cell":"seahaven_towers"}"#,
            r#"{"pyramid":"relaxed"}"#,
            r#"{"pyramid":"classic"}"#,
            r#"{"yukon":"classic"}"#,
            r#"{"yukon":"russian"}"#,
            r#"{"yukon":"alaska"}"#,
            r#"{"yukon":"moosehide"}"#,
            r#"{"yukon":"australian"}"#,
            r#"{"scorpion":"classic"}"#,
            r#"{"scorpion":"wasp"}"#,
            r#"{"scorpion":"three_blind_mice"}"#,
            r#""golf""#,
            r#""tri_peaks""#,
            r#""canfield""#,
            r#""belle_lucie""#,
            r#"{"monte_carlo":"classic"}"#,
            r#"{"monte_carlo":"thirteens"}"#,
            r#""nestor""#,
        ],
    );
    let instruction = "the stored variants changed. Append a migration in src/storage/schema.rs \
        to raise user_version (never edit a released migration; the new migration may be a no-op \
        when only stored values changed, so an older game refuses the file untouched instead of \
        misreading it), and update the pinned schema version and variant list in this test to match";
    let stored: Vec<String> = Variant::DEFINED
        .iter()
        .map(|variant| serde_json::to_string(variant).expect("a variant serializes"))
        .collect();
    assert_eq!(
        SqliteStorage::supported_schema_version(),
        PINNED_SCHEMA.0,
        "{instruction}"
    );
    assert_eq!(stored.join(" "), PINNED_SCHEMA.1.join(" "), "{instruction}");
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
            "INSERT INTO saved_games (variant, game_id, record, elapsed_ms, app_version, saved_seq)
             VALUES ('{\"klondike\":\"one\"}', ?1, 'not json', 0, '0', 1)",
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
