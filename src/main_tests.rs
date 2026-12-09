//! Tests of the entry point: the locale from the environment, the zone of the statistics history
//! and the texts of the command-line keys.

use super::*;

#[test]
fn the_environment_selects_a_complete_locale_by_language_else_english() {
    assert_eq!(locale_for(Some("pl_PL.UTF-8")), Locale::PlPl);
    assert_eq!(locale_for(Some("en_US.UTF-8")), Locale::EnUs);
    assert_eq!(locale_for(Some("en_GB")), Locale::EnUs);
    assert_eq!(locale_for(Some("C")), Locale::EnUs);
    assert_eq!(locale_for(None), Locale::EnUs);
    for (tag, locale) in [
        ("de_AT.UTF-8", Locale::DeDe),
        ("pt_PT", Locale::PtBr),
        ("uk_UA.UTF-8", Locale::UkUa),
    ] {
        assert_eq!(locale_for(Some(tag)), locale.or_source(), "{tag}");
    }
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
