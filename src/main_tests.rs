//! Tests of the entry point: the zone of the statistics history and the texts of the
//! command-line keys.

use oxysol_tui::i18n::Locale;

use super::*;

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
        "cli.error_unknown_game",
        "cli.error_unknown_language",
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
        for needle in ["--game <id>", "--lang <tag>"] {
            assert!(help.contains(needle), "{} lacks {needle}", locale.id());
        }
        let lines: Vec<&str> = help.lines().collect();
        for code in ["  0  ", "  1  ", "  2  "] {
            assert!(
                lines.iter().any(|line| line.starts_with(code)),
                "{} lacks exit code {code}",
                locale.id()
            );
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn english_help_fits_80_columns() {
    i18n::set_locale(Locale::EnUs);
    for line in i18n::t("cli.help").lines() {
        assert!(
            line.chars().count() <= 80,
            "{} columns: {line}",
            line.chars().count()
        );
    }
}

#[test]
fn the_damaged_database_text_names_the_real_corrupt_file_in_every_locale() {
    let expected_name =
        oxysol::storage::quarantine_path(std::path::Path::new(oxysol::paths::DATABASE_FILE))
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        let text = i18n::t("common.error.database_damaged");
        assert!(
            text.contains(&expected_name),
            "{} does not name {expected_name}: {text}",
            locale.id()
        );
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn storage_and_tui_io_errors_keep_their_sources_in_formatted_logs() {
    use oxysol_tui::{StorageError, TuiError};
    use std::io;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Buf(Arc<Mutex<Vec<u8>>>);
    struct Guard(Arc<Mutex<Vec<u8>>>);
    impl io::Write for Guard {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if let Ok(mut guard) = self.0.lock() {
                guard.extend_from_slice(buf);
            }
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Buf {
        type Writer = Guard;
        fn make_writer(&'a self) -> Self::Writer {
            Guard(Arc::clone(&self.0))
        }
    }

    let buffer = Buf::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buffer.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::ERROR)
        .finish();
    let storage_err = StorageError::Io(io::Error::new(
        io::ErrorKind::PermissionDenied,
        "disk locked",
    ));
    let tui_err = TuiError::Io(io::Error::new(io::ErrorKind::BrokenPipe, "pipe closed"));

    tracing::subscriber::with_default(subscriber, || {
        tracing::callsite::rebuild_interest_cache();
        tracing::error!(
            target: "oxysol::critical",
            error = &storage_err as &dyn std::error::Error,
            "the database cannot be opened"
        );
        tracing::error!(
            error = &tui_err as &dyn std::error::Error,
            "the terminal interface stopped"
        );
    });

    let bytes = buffer.0.lock().map(|g| g.clone()).unwrap_or_default();
    let log = String::from_utf8_lossy(&bytes);
    assert!(log.contains("storage I/O failed"), "{log}");
    assert!(log.contains("disk locked"), "{log}");
    assert!(log.contains("terminal input or output failed"), "{log}");
    assert!(log.contains("pipe closed"), "{log}");
}
