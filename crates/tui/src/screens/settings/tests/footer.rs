//! The footer of the settings screen names Left/Right (value change) and Shift+Tab / Tab (tabs).

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField};
use super::super::tabs::Tab;
use super::{focus_in_tab, open_settings};
use crate::action::Nav;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;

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
        let arrows = tf("settings.footer.arrows", &[("arrows", "◄ ►")]);
        let prev = primary_key(Nav::FocusPrevious).unwrap_or_default();
        let next = primary_key(Nav::FocusNext).unwrap_or_default();
        let tabs = tf("settings.footer.tabs", &[("prev", &prev), ("next", &next)]);
        let footer = footer_line(&h.lines());
        assert!(footer.contains(&arrows), "{locale:?}: {footer:?}");
        assert!(footer.contains(&tabs), "{locale:?}: {footer:?}");
        let change = t("settings.footer.change");
        assert!(footer.contains(change.as_ref()), "{locale:?}: {footer:?}");
        assert_eq!(
            footer.matches(change.as_ref()).count(),
            1,
            "{locale:?}: the footer names Change once: {footer:?}"
        );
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
    focus_in_tab(&mut h, Tab::Gameplay, Field::ClearHistory);
    let footer = footer_line(&h.lines());
    assert!(!footer.contains('◄') && !footer.contains('►'), "{footer:?}");
    assert!(footer.contains(&*t("settings.footer.change")), "{footer:?}");
    assert!(footer.contains(&*t("help.action.back")), "{footer:?}");
}
