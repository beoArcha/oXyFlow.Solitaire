//! Tests of the startup language order and of reading the saved language.

use super::*;

#[test]
fn the_saved_language_beats_the_system_and_the_environment() {
    let env = [Some("fr-FR"), Some("de-DE"), Some("pl-PL")];
    assert_eq!(
        pick_startup_locale(Some(Locale::PlPl), Some("de-DE"), &env),
        Locale::PlPl
    );
    assert_eq!(
        pick_startup_locale(Some(Locale::JaJp), Some("de-DE"), &env),
        Locale::EnUs
    );
}

#[test]
fn the_system_language_beats_the_environment_and_unknown_names_are_skipped() {
    let env = [Some("fr-FR"), Some("de-DE"), Some("pl-PL")];
    assert_eq!(pick_startup_locale(None, Some("de-DE"), &env), Locale::DeDe);
    assert_eq!(pick_startup_locale(None, Some("ko-KR"), &env), Locale::FrFr);
    assert_eq!(pick_startup_locale(None, None, &env), Locale::FrFr);
}

#[test]
fn the_environment_order_is_lc_all_lc_messages_lang_else_english() {
    assert_eq!(
        pick_startup_locale(None, None, &[Some("de_AT.UTF-8"), Some("pl-PL"), None]),
        Locale::DeDe
    );
    assert_eq!(
        pick_startup_locale(None, None, &[None, Some("pt_PT"), Some("pl-PL")]),
        Locale::PtBr
    );
    assert_eq!(
        pick_startup_locale(None, None, &[Some(""), None, Some("uk_UA.UTF-8")]),
        Locale::UkUa
    );
    assert_eq!(
        pick_startup_locale(None, None, &[Some("xx_YY"), Some("de_DE"), None]),
        Locale::DeDe
    );
    assert_eq!(
        pick_startup_locale(None, None, &[Some("pl_PL.UTF-8"), None, None]),
        Locale::PlPl
    );
    assert_eq!(
        pick_startup_locale(None, None, &[Some("en_GB"), None, None]),
        Locale::EnUs
    );
    assert_eq!(
        pick_startup_locale(None, None, &[None, None, None]),
        Locale::EnUs
    );
    assert_eq!(
        pick_startup_locale(None, None, &[Some("C"), None, None]),
        Locale::EnUs
    );
}

#[test]
fn the_saved_locale_comes_from_the_database_without_creating_it() {
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("oxysol.db");
    assert_eq!(saved_locale_at(&file), None);
    assert!(!file.exists());
    let conn = rusqlite::Connection::open(&file).expect("database");
    conn.execute_batch(
        "CREATE TABLE settings (id INTEGER PRIMARY KEY CHECK (id = 1), json TEXT NOT NULL);",
    )
    .expect("schema");
    conn.execute(
        "INSERT INTO settings (id, json) VALUES (1, ?1)",
        rusqlite::params![r#"{"locale":"de-DE"}"#],
    )
    .expect("row");
    drop(conn);
    assert_eq!(saved_locale_at(&file), Some(Locale::DeDe));
}
