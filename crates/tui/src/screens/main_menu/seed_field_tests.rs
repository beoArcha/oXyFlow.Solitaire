//! Caret movement, editing, digits-only rejection, ASCII/no-color visibility, mouse placement,
//! button navigation and menu cues of the seed typing field.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::action::Screen;
use crate::audio::SoundCue;
use crate::i18n::t;
use crate::input::Input;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

fn open_typing(h: &mut Harness) {
    h.open_menu_entry("new_game_from_seed");
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
}

fn type_digits(h: &mut Harness, text: &str) {
    for c in text.chars() {
        h.type_char(c);
    }
}

fn field_text(h: &mut Harness) -> String {
    let lines = h.lines();
    lines
        .into_iter()
        .find(|line| line.contains("[ ") && line.contains(']'))
        .unwrap_or_default()
}

fn click_in_field(h: &mut Harness, needle: &str, offset: u16) {
    let (column, row) = h.find(needle).expect("needle in field");
    h.click(column + offset, row);
}

#[test]
fn caret_moves_with_left_right_home_and_end_and_clamps_at_both_ends() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "1234");
    assert!(field_text(&mut h).contains("1234_"));
    h.press(KeyCode::Right);
    assert!(field_text(&mut h).contains("1234_"));
    h.press(KeyCode::Left);
    assert!(field_text(&mut h).contains("123_4"));
    h.press(KeyCode::Home);
    assert!(field_text(&mut h).contains("_1234"));
    h.press(KeyCode::Left);
    assert!(field_text(&mut h).contains("_1234"));
    h.press(KeyCode::Right);
    assert!(field_text(&mut h).contains("1_234"));
    h.press(KeyCode::End);
    assert!(field_text(&mut h).contains("1234_"));
}

#[test]
fn typing_inserts_at_caret_in_middle_and_at_both_ends() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "24");
    h.press(KeyCode::Left);
    h.type_char('3');
    assert!(field_text(&mut h).contains("23_4"));
    h.press(KeyCode::Home);
    h.type_char('1');
    assert!(field_text(&mut h).contains("1_234"));
    h.press(KeyCode::End);
    h.type_char('5');
    assert!(field_text(&mut h).contains("12345_"));
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(h.app.board().session().is_some_and(|s| s.seed() == 12_345));
}

#[test]
fn backspace_and_delete_remove_around_caret_and_clear_error_only_on_edit() {
    let error = t("menu.seed.error_not_numeric").into_owned();
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "1234");
    h.press(KeyCode::Left);
    h.press(KeyCode::Left);
    h.type_char('x');
    assert!(h.text().contains(&error));
    assert!(field_text(&mut h).contains("12_34"));
    h.press(KeyCode::Delete);
    assert!(field_text(&mut h).contains("12_4"));
    assert!(!h.text().contains(&error));
    h.press(KeyCode::Backspace);
    assert!(field_text(&mut h).contains("1_4"));
    h.press(KeyCode::Home);
    h.type_char('x');
    assert!(h.text().contains(&error));
    h.press(KeyCode::Backspace);
    assert!(h.text().contains(&error));
    assert!(field_text(&mut h).contains("_14"));
    h.press(KeyCode::End);
    assert!(h.text().contains(&error));
    h.press(KeyCode::Delete);
    assert!(h.text().contains(&error));
    h.press(KeyCode::Backspace);
    assert!(!h.text().contains(&error));
    assert!(field_text(&mut h).contains("1_"));
}

#[test]
fn non_digits_show_error_and_ctrl_or_alt_keys_are_ignored() {
    let error = t("menu.seed.error_not_numeric").into_owned();
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "12");
    for bad in ['a', ' ', '-', 'Z', 'é'] {
        h.type_char(bad);
        assert!(h.text().contains(&error), "{bad:?}");
        assert!(field_text(&mut h).contains("12_"), "{bad:?}");
    }
    h.type_char('3');
    assert!(!h.text().contains(&error));
    assert!(field_text(&mut h).contains("123_"));
    for modifiers in [KeyModifiers::CONTROL, KeyModifiers::ALT] {
        h.send(Input::Key(KeyEvent::new(KeyCode::Char('a'), modifiers)));
        assert!(!h.text().contains(&error), "{modifiers:?}");
        assert!(field_text(&mut h).contains("123_"), "{modifiers:?}");
    }
}

#[test]
fn caret_is_visible_without_color_and_in_ascii_mode() {
    let storage = MemoryStorage {
        settings: Some(Settings::for_caps(&PLAIN)),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, PLAIN, 100, 30);
    open_typing(&mut h);
    type_digits(&mut h, "1234");
    h.press(KeyCode::Left);
    h.press(KeyCode::Left);
    let line = field_text(&mut h);
    assert!(line.contains("> [ 12_34"), "{line}");
    assert!(line.is_ascii(), "{line}");
}

#[test]
fn mouse_click_places_caret_at_clicked_position_focused_and_unfocused() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 120, 40);
    open_typing(&mut h);
    type_digits(&mut h, "1234");
    click_in_field(&mut h, "1234_", 2);
    assert!(field_text(&mut h).contains("12_34"));
    click_in_field(&mut h, "12_34", 4);
    assert!(field_text(&mut h).contains("123_4"));
    click_in_field(&mut h, "123_4", 10);
    assert!(field_text(&mut h).contains("1234_"));
    click_in_field(&mut h, "1234_", 0);
    assert!(field_text(&mut h).contains("_1234"));
    h.press(KeyCode::Tab);
    assert!(h.text().contains("► Continue ◄"));
    click_in_field(&mut h, "1234", 2);
    assert!(field_text(&mut h).contains("12_34"));
    h.press(KeyCode::Tab);
    click_in_field(&mut h, "1234", 4);
    assert!(field_text(&mut h).contains("1234_"));
}

#[test]
fn left_and_right_still_switch_buttons_and_tab_order_stays() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "42");
    h.press(KeyCode::Left);
    assert!(field_text(&mut h).contains("4_2"));
    h.press(KeyCode::Tab);
    assert!(h.text().contains("► Continue ◄"));
    h.press(KeyCode::Right);
    assert!(h.text().contains("► Esc: Back ◄"));
    h.press(KeyCode::Left);
    assert!(h.text().contains("► Continue ◄"));
    h.press(KeyCode::Tab);
    assert!(h.text().contains("► Esc: Back ◄"));
    h.press(KeyCode::Tab);
    assert!(field_text(&mut h).contains("► [ 4_2"));
}

#[test]
fn delete_and_caret_keys_play_no_refusal_sound() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "1234");
    for code in [
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Home,
        KeyCode::End,
        KeyCode::Left,
        KeyCode::Left,
        KeyCode::Delete,
        KeyCode::Backspace,
    ] {
        h.audio.borrow_mut().cues.clear();
        h.press(code);
        let cues = h.audio.borrow().cues.clone();
        assert!(
            !cues.contains(&SoundCue::MenuUnavailable),
            "{code:?} emitted {cues:?}"
        );
        assert!(cues.is_empty(), "{code:?} emitted {cues:?}");
    }
}
