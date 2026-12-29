//! The key line of the settings screen: what it names on a row that can be changed, on a switch, on
//! an action and under a window.

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField};
use super::super::tabs::Tab;
use super::{focus_in_tab, open_settings};
use crate::action::{Nav, Screen, SettingsCommand};
use crate::i18n::{Locale, set_locale, t};
use crate::input::primary_key;
use crate::screens::Effect;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::controls::keys::{keyed, labelled};

/// Keys that share one label, as the key line names them.
fn keys_of(navs: &[Nav], label: &str) -> String {
    let names = navs.iter().filter_map(|nav| primary_key(*nav));
    labelled(&names.collect::<Vec<_>>().join("/"), label)
}

fn footer_line(lines: &[String]) -> String {
    lines
        .iter()
        .rev()
        .find(|line| !line.trim().is_empty())
        .cloned()
        .unwrap_or_default()
}

#[test]
fn the_footer_names_the_arrows_and_tab_keys_in_every_locale() {
    for locale in Locale::offered() {
        set_locale(locale);
        let mut h = open_settings();
        h.resize(100, 30);
        let change = t("settings.footer.change");
        let changes = keys_of(&[Nav::Left, Nav::Right, Nav::Select], &change);
        let tabs = keyed(Nav::FocusNext, &t("help.tab.next"));
        let footer = footer_line(&h.lines());
        assert!(footer.contains(&changes), "{locale:?}: {footer:?}");
        assert!(footer.contains(&tabs), "{locale:?}: {footer:?}");
        assert_eq!(
            footer.matches(change.as_ref()).count(),
            1,
            "{locale:?}: the footer names Change once: {footer:?}"
        );
    }
    set_locale(Locale::EnUs);
}

/// The hints for moving pay for the reset: a line that is too narrow drops them from the left, and even
/// at the smallest size the key of the tabs is still there.
#[test]
fn a_changed_row_names_its_reset_beside_tab_back_and_help_in_every_locale() {
    for locale in Locale::offered() {
        let storage = MemoryStorage {
            settings: Some(Settings {
                locale,
                low_vision_offered: true,
                ..Settings::default()
            }),
            ..MemoryStorage::new()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, 160, 30);
        h.app.apply(Effect::Goto(Screen::Settings));
        focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::GAME_MUSIC));
        h.press(KeyCode::Right);
        let tabs = keyed(Nav::FocusNext, &t("help.tab.next"));
        let hints = [
            tabs,
            keyed(SettingsCommand::ResetRow, &t("settings.footer.reset_row")),
            keyed(Nav::Back, &t("help.action.back")),
            keyed(Nav::Help, &t("help.action.help")),
        ];
        for width in [160, 100] {
            h.resize(width, 30);
            let footer = footer_line(&h.lines());
            for hint in &hints {
                assert!(
                    footer.contains(hint),
                    "{locale:?} {width}: {hint:?} in {footer:?}"
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_arrows_in_the_footer_really_change_the_focused_row() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Theme);
    let before = h.app.settings().theme;
    h.press(KeyCode::Right);
    let forward = h.app.settings().theme;
    h.press(KeyCode::Left);
    assert_ne!(forward, before);
    assert_eq!(h.app.settings().theme, before);
}

#[test]
fn sound_row_footer_names_arrows_tabs_enter_on_off_and_back_in_every_locale() {
    for locale in Locale::offered() {
        set_locale(locale);
        let mut h = open_settings();
        h.resize(100, 30);
        focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
        let arrows = keys_of(&[Nav::Left, Nav::Right], &t("settings.footer.change"));
        let tabs = keyed(Nav::FocusNext, &t("help.tab.next"));
        let toggle = keyed(Nav::Select, &t("settings.footer.toggle"));
        let back = keyed(Nav::Back, &t("help.action.back"));
        let footer = footer_line(&h.lines());
        assert!(footer.chars().count() <= 100, "{locale:?}: {footer:?}");
        assert!(footer.contains(&arrows), "{locale:?}: {footer:?}");
        assert!(footer.contains(&tabs), "{locale:?}: {footer:?}");
        assert!(footer.contains(&toggle), "{locale:?}: {footer:?}");
        assert!(footer.contains(&back), "{locale:?}: {footer:?}");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn clear_history_footer_omits_the_arrows() {
    let mut h = open_settings();
    h.resize(100, 30);
    focus_in_tab(&mut h, Tab::System, Field::ClearHistory);
    let footer = footer_line(&h.lines());
    assert!(!footer.contains("Left/Right"), "{footer:?}");
    assert!(footer.contains(&*t("settings.footer.change")), "{footer:?}");
    assert!(footer.contains(&*t("help.action.back")), "{footer:?}");
}

#[test]
fn a_window_over_the_settings_hides_the_keys_it_takes() {
    let last_row = |h: &mut Harness| h.lines().last().cloned().unwrap_or_default();
    let back = t("help.action.back").into_owned();
    for open in [
        |h: &mut Harness| {
            focus_in_tab(h, Tab::Sound, Field::Sound(SoundField::Player));
            h.press(KeyCode::Enter);
        },
        |h: &mut Harness| h.type_char('?'),
        |h: &mut Harness| h.type_char('q'),
    ] {
        let mut h = open_settings();
        h.resize(100, 30);
        open(&mut h);
        assert_eq!(last_row(&mut h).trim(), "", "{}", h.text());
        h.press(KeyCode::Esc);
        assert!(last_row(&mut h).contains(&back), "{}", h.text());
    }
}

#[test]
fn a_docked_help_window_leaves_the_keys_of_the_settings() {
    let mut h = open_settings();
    h.resize(160, 50);
    h.type_char('?');
    h.type_char('d');
    let last_row = h.lines().last().cloned().unwrap_or_default();
    assert!(
        last_row.contains(t("help.action.back").as_ref()),
        "{}",
        h.text()
    );
}
