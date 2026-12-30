use ratatui::crossterm::event::KeyCode;

use super::support::{open_stats, three_games};
use crate::action::{Nav, Screen};
use crate::i18n::{Locale, set_locale, t};
use crate::input::primary_key;
use crate::screens::stats::Button;
use crate::screens::stats::view::shown_button;
use crate::settings::Settings;
use crate::test_support::Harness;
use crate::widgets::controls::keys::{BUTTONS_KEY, CHOOSE_KEY, keyed, labelled};

/// The keys the buttons name, in the order they are drawn.
fn buttons() -> Vec<String> {
    [
        Button::Replay,
        Button::Copy,
        Button::Check,
        Button::CheckAll,
        Button::Back,
    ]
    .into_iter()
    .map(|button| shown_button(button).label())
    .collect()
}

fn open(locale: Locale, width: u16, height: u16) -> Harness {
    set_locale(locale);
    let mut storage = three_games();
    storage.settings = Some(Settings {
        locale,
        ..Settings::default()
    });
    open_stats(storage, width, height)
}

#[test]
fn every_offered_language_shows_all_actions_uncut_at_100_by_30() {
    for locale in Locale::offered() {
        let mut h = open(locale, 100, 30);
        for enter in [
            "stats.button.replay",
            "stats.button.replay",
            "stats.button.copy",
            "stats.button.check",
            "stats.button.check_all",
            "stats.button.back",
        ] {
            let lines = h.lines();
            let first = lines
                .iter()
                .position(|line| line.contains("[ "))
                .unwrap_or_default();
            let last = lines
                .iter()
                .rposition(|line| line.contains(']') || line.contains('◄'))
                .unwrap_or(first);
            let row = lines[first..=last].join("\n");
            for expected in buttons() {
                let whole = [format!("[ {expected} ]"), format!("► {expected} ◄")];
                assert!(
                    whole.iter().any(|button| row.contains(button)),
                    "{locale:?} 100x30: {expected:?} is not among the buttons {row:?}"
                );
            }
            let footer = &lines[lines.len() - 1];
            for expected in [
                keyed(Nav::FocusNext, &t(BUTTONS_KEY)),
                keyed(Nav::Select, &t(enter)),
                keyed(Nav::Help, &t("help.action.help")),
            ] {
                assert!(
                    footer.contains(&expected),
                    "{locale:?} 100x30: {expected:?} is not in the footer {footer:?}"
                );
            }
            h.press(KeyCode::Tab);
        }
        assert_eq!(h.app.screen(), Screen::Stats);
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_wide_screen_shows_the_full_footer_in_every_offered_language() {
    for locale in Locale::offered() {
        let mut h = open(locale, 200, 60);
        let footer = h.lines().last().cloned().unwrap_or_default();
        let arrows = [Nav::Up, Nav::Down].map(|nav| primary_key(nav).unwrap_or_default());
        let expected = [
            labelled(&arrows.join("/"), &t(CHOOSE_KEY)),
            keyed(Nav::FocusNext, &t(BUTTONS_KEY)),
            keyed(Nav::Select, &t("stats.button.replay")),
            keyed(Nav::Help, &t("help.action.help")),
        ];
        let mut end = 0;
        for text in &expected {
            let Some(offset) = footer[end..].find(text.as_str()) else {
                panic!("{locale:?} 200x60: {text:?} is not in the footer {footer:?}");
            };
            let start = end + offset;
            if end > 0 {
                let gap = &footer[end..start];
                assert!(
                    gap.contains(' ') && gap.trim().is_empty(),
                    "{locale:?} 200x60: no space between two entries in {footer:?}"
                );
            }
            end = start + text.len();
        }
        assert_eq!(h.app.screen(), Screen::Stats);
    }
    set_locale(Locale::EnUs);
}
