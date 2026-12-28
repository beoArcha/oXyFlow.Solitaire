//! Dialogs and lists that close because a value was chosen in them, and the keys of an open text
//! field.

use ratatui::crossterm::event::KeyCode;

use super::super::menu_cues_tests::{click_label, cues_of, key, settings_screen};
use super::*;
use crate::audio::{AudioChannel, SoundCue};
use crate::dialog::DialogRequest;
use crate::i18n::{Locale, t};
use crate::screens::Effect;
use crate::settings::GlyphMode;
use crate::test_support::Harness;
use crate::widgets::overlay::TextDialog;

fn graphics_check() -> Harness {
    let mut h = settings_screen();
    h.app.open_graphics_check();
    h
}

fn open_language_list() -> Harness {
    let mut h = Harness::new();
    h.press(KeyCode::Up);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
    h
}

fn game_list_searching(text: &str) -> Harness {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.press(KeyCode::Down);
    h.type_char('/');
    for c in text.chars() {
        h.type_char(c);
    }
    h
}

#[test]
fn yes_in_the_graphics_check_is_a_select_by_key_and_by_click() {
    let mut h = graphics_check();
    h.press(KeyCode::Left);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuSelect]);
    assert_eq!(h.app.settings().glyph_mode, GlyphMode::Font);
    let mut h = graphics_check();
    assert_eq!(
        click_label(&mut h, &t("common.dialog.yes")),
        [SoundCue::MenuSelect]
    );
}

#[test]
fn no_in_the_graphics_check_opens_the_notice_and_the_notice_closes_with_a_back() {
    let mut h = graphics_check();
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuOpen]);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Alert { .. }))
    ));
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuBack]);
}

#[test]
fn a_new_language_steps_and_the_old_one_goes_back() {
    let step = SoundCue::MenuStep(AudioChannel::Effects);
    let mut h = open_language_list();
    h.press(KeyCode::Down);
    assert_eq!(key(&mut h, KeyCode::Enter), [step]);
    assert_eq!(h.app.settings().locale, Locale::PlPl);

    let mut h = open_language_list();
    assert_eq!(click_label(&mut h, Locale::PlPl.own_name()), [step]);

    let mut h = open_language_list();
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuBack]);
}

#[test]
fn backspace_in_a_text_field_is_as_silent_as_typing() {
    let mut h = game_list_searching("sp");
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    assert_eq!(key(&mut h, KeyCode::Backspace), []);
    let mut h = settings_screen();
    click_label(&mut h, &t("settings.tab.sound"));
    h.type_char('4');
    assert_eq!(key(&mut h, KeyCode::Backspace), []);
}

#[test]
fn a_dialog_over_a_text_field_keeps_its_cues() {
    let mut h = game_list_searching("sp");
    h.app.apply(Effect::Open(DialogRequest::Help));
    assert!(h.app.modal_takes_keys());
    let docked = cues_of(&mut h, |h| h.type_char('d'));
    assert_eq!(docked, [SoundCue::MenuStep(AudioChannel::Effects)]);
}
