use ratatui::crossterm::event::KeyCode;

use super::support::{open_stats, three_games};
use crate::action::{Action, Nav, Screen, StatsCommand};
use crate::i18n::{Locale, set_locale, t, t_keys};
use crate::input::primary_key;
use crate::settings::Settings;
use crate::test_support::Harness;

/// The drawn text of a footer entry: the primary key of `action` from the key table and the
/// localized label of the screen, so the test follows the key table when a binding changes.
fn entry(action: impl Into<Action>, label: &str) -> String {
    let action = action.into();
    let key = primary_key(action).unwrap_or_default();
    format!("{key} {}", t(label))
}

/// The action entries of the statistics footer, in the order they are drawn: play again, copy,
/// check, check all, Esc and Help. They never drop, at any width.
fn actions() -> Vec<String> {
    [
        (Action::Nav(Nav::Select), "stats.footer_replay"),
        (Action::Stats(StatsCommand::CopySeed), "stats.footer_copy"),
        (
            Action::Stats(StatsCommand::CheckWinnable),
            "stats.footer_check",
        ),
        (
            Action::Stats(StatsCommand::CheckAllWinnable),
            "stats.footer_check_all",
        ),
        (Action::Nav(Nav::Back), "stats.footer_back"),
        (Action::Nav(Nav::Help), "help.action.help"),
    ]
    .into_iter()
    .map(|(action, label)| entry(action, label))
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
            "stats.footer_replay",
            "stats.footer_replay",
            "stats.footer_copy",
            "stats.footer_check",
            "stats.footer_check_all",
            "stats.footer_back",
        ] {
            let footer = h.lines().last().cloned().unwrap_or_default();
            let others = actions().into_iter().skip(1);
            for expected in others.chain([entry(Nav::Select, enter)]) {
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
        let mut expected = vec![
            t_keys("stats.footer_list"),
            entry(Action::Nav(Nav::FocusNext), "stats.footer_focus"),
        ];
        expected.extend(actions());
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
