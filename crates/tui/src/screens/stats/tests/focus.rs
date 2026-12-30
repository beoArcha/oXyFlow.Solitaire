//! Tab and Shift+Tab on the statistics screen: the history list, then the buttons, wrapping at both
//! ends. Enter and Space press the focused element.

use ratatui::crossterm::event::KeyCode;

use super::support::{open_stats, three_games};
use crate::action::Screen;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use crate::widgets::focus::marked_text;

const REPLAY: &str = "Play again";
const COPY: &str = "c: Copy seed";
const CHECK: &str = "w: Check";
const CHECK_ALL: &str = "Shift+W: Check all";
const BACK: &str = "Esc: Back ◄";

fn focused(h: &mut Harness) -> Option<String> {
    marked_text(&h.lines(), "►")
}

fn on_list(text: Option<String>) -> bool {
    text.is_some_and(|text| text.contains("33"))
}

fn on_button(text: Option<String>, label: &str) -> bool {
    text.is_some_and(|text| text.starts_with(label))
}

#[test]
fn the_newest_game_has_the_focus_at_first() {
    let mut h = open_stats(three_games(), 100, 30);
    assert!(on_list(focused(&mut h)));
}

#[test]
fn tab_walks_the_list_then_the_buttons_and_wraps_to_the_list() {
    let mut h = open_stats(three_games(), 100, 30);
    h.press(KeyCode::Tab);
    assert!(on_button(focused(&mut h), REPLAY));
    h.press(KeyCode::Tab);
    assert!(on_button(focused(&mut h), COPY));
    h.press(KeyCode::Tab);
    assert!(on_button(focused(&mut h), CHECK));
    h.press(KeyCode::Tab);
    assert!(on_button(focused(&mut h), CHECK_ALL));
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h).as_deref(), Some(BACK));
    h.press(KeyCode::Tab);
    assert!(on_list(focused(&mut h)));
}

#[test]
fn shift_tab_from_the_list_wraps_to_back() {
    let mut h = open_stats(three_games(), 100, 30);
    h.press(KeyCode::BackTab);
    assert_eq!(focused(&mut h).as_deref(), Some(BACK));
    h.press(KeyCode::BackTab);
    assert!(on_button(focused(&mut h), CHECK_ALL));
}

#[test]
fn enter_on_the_list_and_on_play_again_both_replay_the_selected_seed() {
    let mut h = open_stats(three_games(), 100, 30);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.seed()), Some(33));

    let mut h = open_stats(three_games(), 100, 30);
    h.press(KeyCode::Tab);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.seed()), Some(33));
}

#[test]
fn space_on_copy_seed_copies_the_selected_seed() {
    let mut h = open_stats(three_games(), 100, 30);
    h.press(KeyCode::Tab);
    h.press(KeyCode::Tab);
    h.type_char(' ');
    assert_eq!(
        h.clipboard.borrow().copies,
        vec!["klondike_one 33".to_owned()]
    );
    assert_eq!(h.app.screen(), Screen::Stats);
}

#[test]
fn enter_on_back_returns_to_the_menu() {
    let mut h = open_stats(three_games(), 100, 30);
    h.press(KeyCode::BackTab);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn down_takes_the_focus_back_to_the_list_and_moves_the_selection() {
    let mut h = open_stats(three_games(), 100, 30);
    h.press(KeyCode::Tab);
    h.press(KeyCode::Down);
    assert!(focused(&mut h).is_some_and(|text| text.contains("22")));
}

#[test]
fn without_games_the_list_and_back_are_the_only_stops() {
    let mut h = open_stats(MemoryStorage::new(), 100, 30);
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h).as_deref(), Some(BACK));
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h), None);
}

#[test]
fn left_and_right_move_between_the_buttons_and_leave_the_list_alone() {
    let mut h = open_stats(three_games(), 100, 30);
    h.press(KeyCode::Right);
    h.press(KeyCode::Left);
    assert!(on_list(focused(&mut h)));
    h.press(KeyCode::Tab);
    for label in [COPY, CHECK, CHECK_ALL, BACK, REPLAY] {
        h.press(KeyCode::Right);
        assert!(on_button(focused(&mut h), label), "{label}");
    }
    for label in [BACK, CHECK_ALL, CHECK, COPY, REPLAY] {
        h.press(KeyCode::Left);
        assert!(on_button(focused(&mut h), label), "{label}");
    }
}

#[test]
fn the_chosen_game_keeps_a_mark_without_color_while_a_button_has_the_focus() {
    for (caps, mark) in [(TRUE_COLOR, "● "), (PLAIN, "* ")] {
        let mut h = Harness::with(three_games(), caps, 100, 30);
        h.open_menu_entry("stats");
        h.press(KeyCode::Down);
        let chosen = |h: &mut Harness| -> Vec<String> {
            let lines = h.lines();
            lines
                .into_iter()
                .filter(|line| line.trim_start().starts_with(mark))
                .collect()
        };
        assert!(chosen(&mut h).is_empty(), "the list has the focus marker");
        h.press(KeyCode::Tab);
        let rows = chosen(&mut h);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(rows[0].contains("22"), "{rows:?}");
    }
}

#[test]
fn the_key_line_names_what_enter_does_for_the_focused_element() {
    let mut h = open_stats(three_games(), 130, 30);
    for label in [
        "Play again",
        "Play again",
        "Copy seed",
        "Check",
        "Check all",
        "Back",
    ] {
        let keys = h.lines().last().cloned().unwrap_or_default();
        assert!(
            keys.contains(&format!("Enter: {label} ")),
            "{label}: {keys}"
        );
        h.press(KeyCode::Tab);
    }
    let mut empty = open_stats(MemoryStorage::new(), 100, 30);
    assert!(!empty.text().contains("Enter"));
    empty.press(KeyCode::Tab);
    assert!(empty.text().contains("Enter: Back"));
}
