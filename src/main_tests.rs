//! Tests of the entry point: the locale from the environment, the zone of the statistics history
//! and the texts of the command-line keys.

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
fn the_saved_locale_is_read_from_the_stored_settings() {
    assert_eq!(saved_locale_in(r#"{"locale":"pl-PL"}"#), Some(Locale::PlPl));
    assert_eq!(saved_locale_in(r#"{"locale":"en-US"}"#), Some(Locale::EnUs));
    assert_eq!(saved_locale_in(r#"{"locale":"xx-YY"}"#), None);
    assert_eq!(saved_locale_in(r#"{"theme":"dark"}"#), None);
    assert_eq!(saved_locale_in("not json"), None);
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

#[test]
fn a_known_offset_is_kept_in_whole_minutes_east_of_utc() {
    let offset = |seconds| UtcOffset::from_whole_seconds(seconds).ok();
    let half_hour = offset(5 * 3600 + 30 * 60).map(Ok);
    let west = offset(-5 * 3600).map(Ok);
    assert_eq!(
        zone_of(half_hour.unwrap_or(Err(IndeterminateOffset))),
        Zone::Local { minutes: 330 }
    );
    assert_eq!(
        zone_of(west.unwrap_or(Err(IndeterminateOffset))),
        Zone::Local { minutes: -300 }
    );
}

#[test]
fn every_cli_key_has_text_in_both_locales() {
    let keys = [
        "cli.version",
        "cli.version_legal",
        "cli.help",
        "cli.usage_error",
        "cli.error_unknown",
        "cli.error_missing_value",
        "cli.error_invalid_value",
        "cli.error_requires",
        "cli.error_conflicts",
        "cli.paths_failed",
        "cli.storage_failed",
        "cli.terminal_failed",
        "cli.output_failed",
        "cli.new_window_failed",
        "cli.log_unavailable",
        "cli.panic",
        "cli.press_enter",
    ];
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        for key in keys {
            assert_ne!(i18n::t(key), key, "{} lacks {key}", locale.id());
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn help_in_every_offered_locale_lists_the_short_options() {
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        let help = i18n::t("cli.help");
        assert!(help.contains("-V, --version"), "{} lacks -V", locale.id());
        assert!(
            help.contains("-f, -fs, --fullscreen"),
            "{} lacks -f",
            locale.id()
        );
    }
    i18n::set_locale(Locale::EnUs);
}
