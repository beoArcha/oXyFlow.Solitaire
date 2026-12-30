//! Caret movement, editing, digits-only rejection, copied-deal paste, ASCII/no-color visibility,
//! mouse placement, button navigation and menu cues of the seed typing field.

use std::time::Duration;

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::action::Screen;
use crate::audio::SoundCue;
use crate::game_ui::variant_label_key;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::Input;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use crate::theme::ThemeId;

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

fn paste(h: &mut Harness, text: &str) {
    h.send(Input::Paste(text.to_owned()));
}

fn error_not_numeric() -> String {
    t("menu.seed.error_not_numeric").into_owned()
}

fn pasted_message(variant: Variant) -> String {
    let game = t(&variant_label_key(variant)).into_owned();
    tf("menu.seed.pasted_deal", &[("game", game.as_str())])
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
        h.now += Duration::from_millis(600);
        h.send(Input::Tick);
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
fn a_bracketed_pasted_deal_replaces_the_field_and_starts_that_game() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "99");
    paste(&mut h, "golf 42");
    assert!(field_text(&mut h).contains("golf 42_"), "{}", h.text());
    assert!(h.text().contains(&pasted_message(Variant::Golf)));
    assert!(!h.text().contains(&error_not_numeric()));
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.variant() == Variant::Golf && s.seed() == 42)
    );
}

#[test]
fn a_pasted_deal_starts_the_same_game_in_every_locale_in_ascii_and_high_contrast_at_100_by_30() {
    for locale in Locale::offered() {
        for (caps, theme) in [(PLAIN, ThemeId::Dark), (TRUE_COLOR, ThemeId::HighContrast)] {
            let storage = MemoryStorage {
                settings: Some(Settings {
                    locale,
                    theme,
                    ..Settings::for_caps(&caps)
                }),
                ..MemoryStorage::new()
            };
            let mut h = Harness::with(storage, caps, 100, 30);
            open_typing(&mut h);
            paste(&mut h, "golf 42");
            let game = t(&variant_label_key(Variant::Golf)).into_owned();
            let message = tf("menu.seed.pasted_deal", &[("game", game.as_str())]);
            let text = h.text();
            assert!(text.contains("golf 42"), "{locale:?} {caps:?}\n{text}");
            assert!(text.contains(&message), "{locale:?} {caps:?}\n{text}");
            h.press(KeyCode::Enter);
            assert_eq!(h.app.screen(), Screen::Board, "{locale:?} {caps:?}");
            assert!(
                h.app
                    .board()
                    .session()
                    .is_some_and(|s| s.variant() == Variant::Golf && s.seed() == 42),
                "{locale:?} {caps:?}"
            );
            set_locale(Locale::EnUs);
        }
    }
}

#[test]
fn a_click_on_the_field_then_paste_accepts_the_deal() {
    let mut h = Harness::new();
    open_typing(&mut h);
    h.press(KeyCode::Tab);
    let (column, row) = h.find("[ ").expect("the seed field");
    h.click(column + 3, row);
    paste(&mut h, "golf 42");
    assert!(field_text(&mut h).contains("golf 42_"), "{}", h.text());
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.variant() == Variant::Golf && s.seed() == 42)
    );
}

#[test]
fn a_bracketed_pasted_plain_seed_is_accepted_and_starts_that_seed() {
    let mut h = Harness::new();
    open_typing(&mut h);
    paste(&mut h, " 00042 ");
    assert!(field_text(&mut h).contains("00042_"), "{}", h.text());
    assert!(!h.text().contains(&error_not_numeric()));
    h.press(KeyCode::Enter);
    assert!(h.app.board().session().is_some_and(|s| s.seed() == 42));
}

#[test]
fn pasted_control_characters_several_lines_long_text_and_unknown_games_are_refused() {
    let mut bad = vec![
        "not_a_game 1".to_owned(),
        "golf\n42".to_owned(),
        "golf 1\ngolf 2".to_owned(),
        "golf\t42".to_owned(),
        "golf\0 42".to_owned(),
        format!("golf {}", "0".repeat(60)),
        "halve 9".to_owned(),
    ];
    bad.push(format!("golf {}\r\n", 42));
    for text in bad {
        let mut h = Harness::new();
        open_typing(&mut h);
        type_digits(&mut h, "7");
        paste(&mut h, &text);
        assert!(!h.text().contains(&text), "{text:?}\n{}", h.text());
        assert!(
            h.text().contains(&error_not_numeric()),
            "{text:?}\n{}",
            h.text()
        );
        assert!(field_text(&mut h).contains("7_"), "{text:?}\n{}", h.text());
        assert_eq!(h.app.screen(), Screen::MainMenu, "{text:?}");
        assert!(h.app.board().session().is_none(), "{text:?}");
    }
    for text in ["", "   "] {
        let mut h = Harness::new();
        open_typing(&mut h);
        paste(&mut h, text);
        assert_eq!(h.app.screen(), Screen::MainMenu, "{text:?}");
        assert!(h.app.board().session().is_none(), "{text:?}");
    }
}

#[test]
fn typing_a_copied_deal_key_by_key_with_a_digit_in_the_game_name_starts_that_game() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "klondike_3 ");
    assert!(!h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(!field_text(&mut h).contains("klondike"), "{}", h.text());
    type_digits(&mut h, "4");
    assert!(
        field_text(&mut h).contains("klondike_three 4_"),
        "{}",
        h.text()
    );
    type_digits(&mut h, "2");
    assert!(
        field_text(&mut h).contains("klondike_three 42_"),
        "{}",
        h.text()
    );
    assert!(
        h.text()
            .contains(&pasted_message(Variant::Klondike(DrawCount::Three)))
    );
    h.now += Duration::from_millis(600);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(
        h.app.board().session().is_some_and(|s| {
            s.variant() == Variant::Klondike(DrawCount::Three) && s.seed() == 42
        })
    );
}

fn type_key_by_key(h: &mut Harness, text: &str) {
    for c in text.chars() {
        if c == '\n' {
            h.press(KeyCode::Enter);
        } else {
            h.type_char(c);
        }
    }
}

#[test]
fn a_refused_key_by_key_paste_drops_its_digits_and_keeps_the_message() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_key_by_key(&mut h, "not_a_game 42");
    assert!(h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(field_text(&mut h).contains("[ _"), "{}", h.text());
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());

    h.now += Duration::from_millis(600);
    type_digits(&mut h, "7");
    type_key_by_key(&mut h, "not_a_game 42");
    assert!(h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(field_text(&mut h).contains("7_"), "{}", h.text());
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn a_key_by_key_deal_replaces_the_field_text() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "7");
    type_key_by_key(&mut h, "golf 42");
    assert!(field_text(&mut h).contains("golf 42_"), "{}", h.text());
    assert!(h.text().contains(&pasted_message(Variant::Golf)));
    assert!(!h.text().contains(&error_not_numeric()));
    h.now += Duration::from_millis(600);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.variant() == Variant::Golf && s.seed() == 42)
    );
}

#[test]
fn a_slow_typist_letter_by_mistake_then_digits_works_as_before() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "7");
    h.type_char('x');
    assert!(h.text().contains(&error_not_numeric()));
    h.now += Duration::from_millis(600);
    type_digits(&mut h, "42");
    assert!(!h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(field_text(&mut h).contains("742_"), "{}", h.text());

    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "7");
    h.type_char('g');
    h.now += Duration::from_millis(600);
    h.send(Input::Tick);
    assert!(h.text().contains(&error_not_numeric()));
    type_digits(&mut h, "42");
    assert!(!h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(field_text(&mut h).contains("742_"), "{}", h.text());
}

#[test]
fn a_key_by_key_line_end_is_refused_without_starting() {
    for paste in ["not_a_game 42\n", "golf 42\n"] {
        let mut h = Harness::new();
        open_typing(&mut h);
        type_digits(&mut h, "7");
        type_key_by_key(&mut h, paste);
        assert!(
            h.text().contains(&error_not_numeric()),
            "{paste:?}\n{}",
            h.text()
        );
        assert!(field_text(&mut h).contains("7_"), "{paste:?}\n{}", h.text());
        assert_eq!(h.app.screen(), Screen::MainMenu, "{paste:?}");
        assert!(h.app.board().session().is_none(), "{paste:?}");
    }
}

#[test]
fn two_key_by_key_lines_are_refused_and_start_nothing() {
    for paste in ["golf 1\ngolf 2", "not_a_game 1\n42"] {
        let mut h = Harness::new();
        open_typing(&mut h);
        type_digits(&mut h, "7");
        type_key_by_key(&mut h, paste);
        assert!(
            h.text().contains(&error_not_numeric()),
            "{paste:?}\n{}",
            h.text()
        );
        assert!(field_text(&mut h).contains("7_"), "{paste:?}\n{}", h.text());
        assert_eq!(h.app.screen(), Screen::MainMenu, "{paste:?}");
        assert!(h.app.board().session().is_none(), "{paste:?}");
    }
}

#[test]
fn an_unknown_game_with_digits_in_its_name_is_refused_whole() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "7");
    type_key_by_key(&mut h, "klondike_9 42");
    assert!(h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(field_text(&mut h).contains("7_"), "{}", h.text());
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn waiting_letters_turn_into_the_digits_only_message_after_500_ms_and_redraw() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "gol");
    assert!(!field_text(&mut h).contains("gol"), "{}", h.text());
    assert!(!h.text().contains(&error_not_numeric()), "{}", h.text());
    h.now += Duration::from_millis(499);
    h.send(Input::Tick);
    assert!(!h.text().contains(&error_not_numeric()), "{}", h.text());
    h.now += Duration::from_millis(1);
    h.send(Input::Tick);
    assert!(h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(!field_text(&mut h).contains("gol"), "{}", h.text());
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn slow_letters_after_the_wait_do_not_start_a_game() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "go");
    h.now += Duration::from_millis(600);
    h.send(Input::Tick);
    assert!(h.text().contains(&error_not_numeric()), "{}", h.text());
    for c in "lf 42".chars() {
        h.now += Duration::from_millis(300);
        h.send(Input::Tick);
        h.type_char(c);
    }
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn enter_while_letters_wait_refuses_without_starting() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "gol");
    h.press(KeyCode::Enter);
    assert!(h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(!field_text(&mut h).contains("gol"), "{}", h.text());
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn tab_while_letters_wait_moves_the_focus_and_refuses() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "gol");
    h.press(KeyCode::Tab);
    assert!(h.text().contains("► Continue ◄"), "{}", h.text());
    assert!(h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(!field_text(&mut h).contains("gol"), "{}", h.text());
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn backspace_while_letters_wait_removes_them_and_a_new_deal_can_still_be_typed() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_digits(&mut h, "gol");
    h.press(KeyCode::Backspace);
    assert!(!h.text().contains(&error_not_numeric()), "{}", h.text());
    assert!(!field_text(&mut h).contains("go"), "{}", h.text());
    type_digits(&mut h, "lf 9");
    assert!(field_text(&mut h).contains("golf 9_"), "{}", h.text());
    h.now += Duration::from_millis(600);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.variant() == Variant::Golf && s.seed() == 9)
    );
}

#[test]
fn arrow_keys_while_letters_wait_end_the_wait_at_once() {
    for code in [KeyCode::Left, KeyCode::Right, KeyCode::Home, KeyCode::End] {
        let mut h = Harness::new();
        open_typing(&mut h);
        type_digits(&mut h, "gol");
        h.press(code);
        assert!(
            h.text().contains(&error_not_numeric()),
            "{code:?}\n{}",
            h.text()
        );
        assert!(
            !field_text(&mut h).contains("gol"),
            "{code:?}\n{}",
            h.text()
        );
        h.now += Duration::from_millis(500);
        h.send(Input::Tick);
        assert_eq!(h.app.screen(), Screen::MainMenu, "{code:?}");
        assert!(h.app.board().session().is_none(), "{code:?}");
    }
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
