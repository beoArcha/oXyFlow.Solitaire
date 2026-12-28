//! The footer of the settings screen names Left/Right (value change) and Shift+Tab / Tab (tabs).

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField};
use super::super::tabs::Tab;
use super::{focus_in_tab, open_settings};
use crate::action::{Nav, Screen, SettingsCommand};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::screens::Effect;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};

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
        let arrows = format!("◄ ► / Enter {change}");
        let prev = primary_key(Nav::FocusPrevious).unwrap_or_default();
        let next = primary_key(Nav::FocusNext).unwrap_or_default();
        let tabs = tf("settings.footer.tabs", &[("prev", &prev), ("next", &next)]);
        let footer = footer_line(&h.lines());
        assert!(footer.contains(&arrows), "{locale:?}: {footer:?}");
        assert!(footer.contains(&tabs), "{locale:?}: {footer:?}");
        assert_eq!(
            footer.matches(change.as_ref()).count(),
            1,
            "{locale:?}: the footer names Change once: {footer:?}"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_changed_row_names_its_reset_in_every_locale_at_the_cost_of_the_tab_keys() {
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
        let prev = primary_key(Nav::FocusPrevious).unwrap_or_default();
        let next = primary_key(Nav::FocusNext).unwrap_or_default();
        let tabs = tf("settings.footer.tabs", &[("prev", &prev), ("next", &next)]);
        let key = primary_key(SettingsCommand::ResetRow).unwrap_or_default();
        let reset = format!("{key} {}", t("settings.footer.reset_row"));
        let narrow = [Locale::DeDe, Locale::PlPl].contains(&locale);
        for (width, shows_tabs) in [(160, true), (100, false)] {
            h.resize(width, 30);
            let footer = footer_line(&h.lines());
            assert!(footer.contains(&reset), "{locale:?} {width}: {footer:?}");
            if narrow || shows_tabs {
                assert_eq!(footer.contains(&tabs), shows_tabs, "{locale:?}: {footer:?}");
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
        let arrows = tf("settings.footer.arrows", &[("arrows", "◄ ►")]);
        let prev = primary_key(Nav::FocusPrevious).unwrap_or_default();
        let next = primary_key(Nav::FocusNext).unwrap_or_default();
        let tabs = tf("settings.footer.tabs", &[("prev", &prev), ("next", &next)]);
        let toggle = format!(
            "{} {}",
            primary_key(Nav::Select).unwrap_or_default(),
            t("settings.footer.toggle")
        );
        let back = format!(
            "{} {}",
            primary_key(Nav::Back).unwrap_or_default(),
            t("help.action.back")
        );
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
    assert!(!footer.contains('◄') && !footer.contains('►'), "{footer:?}");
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
