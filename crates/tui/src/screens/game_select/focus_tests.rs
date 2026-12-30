//! Tab and Shift+Tab on the game selection: the variants list, the undo toggle, then the winnable toggle, wrapping.

use oxysol_core::{MonteCarloRules, Variant};
use ratatui::crossterm::event::KeyCode;

use crate::action::Screen;
use crate::game_ui::variant_label_key;
use crate::i18n::t;
use crate::test_support::Harness;
use crate::widgets::focus::marked_text;

fn toggle_on() -> String {
    super::expected_switch_line("menu.undo_label", "u", true)
}

fn toggle_off() -> String {
    super::expected_switch_line("menu.undo_label", "u", false)
}

fn winnable_off() -> String {
    super::expected_switch_line("settings.row.winnable_only", "w", false)
}

fn select() -> Harness {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h
}

fn focused(h: &mut Harness) -> Option<String> {
    marked_text(&h.lines(), "►").map(|text| {
        if text.starts_with("u: ") || text.starts_with("w: ") {
            return text;
        }
        Variant::ALL
            .into_iter()
            .map(label_of)
            .filter(|label| text.contains(label.as_str()))
            .max_by_key(|label| label.chars().count())
            .unwrap_or(text)
    })
}

fn label_of(variant: Variant) -> String {
    t(&variant_label_key(variant)).into_owned()
}

#[test]
fn the_list_has_the_focus_at_first() {
    let mut h = select();
    assert_eq!(focused(&mut h), Some(label_of(Variant::ALL[0])));
}

#[test]
fn the_focused_helper_names_monte_carlo_thirteens_in_full() {
    let mut h = select();
    let variant = Variant::MonteCarlo(MonteCarloRules::Thirteens);
    h.focus_game_variant(variant);
    assert_eq!(focused(&mut h), Some(label_of(variant)));
}

#[test]
fn tab_moves_the_focus_from_the_list_to_the_undo_toggle() {
    let mut h = select();
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h).as_deref(), Some(toggle_on().as_str()));
    assert_eq!(
        h.lines().iter().filter(|line| line.contains('►')).count(),
        1
    );
}

#[test]
fn tab_from_the_undo_toggle_reaches_the_winnable_toggle_and_then_the_list() {
    let mut h = select();
    h.press(KeyCode::Tab);
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h).as_deref(), Some(winnable_off().as_str()));
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h), Some(label_of(Variant::ALL[0])));
}

#[test]
fn shift_tab_from_the_list_wraps_to_the_winnable_toggle() {
    let mut h = select();
    h.press(KeyCode::BackTab);
    assert_eq!(focused(&mut h).as_deref(), Some(winnable_off().as_str()));
    h.press(KeyCode::BackTab);
    assert_eq!(focused(&mut h).as_deref(), Some(toggle_on().as_str()));
}

#[test]
fn enter_on_the_toggle_switches_undo_and_starts_no_game() {
    let mut h = select();
    h.press(KeyCode::Tab);
    h.press(KeyCode::Enter);
    assert!(h.text().contains(toggle_off().as_str()));
    assert!(!h.app.settings().undo_allowed);
    assert_eq!(h.app.screen(), Screen::GameSelect);
}

#[test]
fn space_on_the_toggle_switches_undo_back() {
    let mut h = select();
    h.press(KeyCode::Tab);
    h.type_char(' ');
    assert!(h.text().contains(toggle_off().as_str()));
    h.type_char(' ');
    assert!(h.text().contains(toggle_on().as_str()));
    assert!(h.app.settings().undo_allowed);
}

#[test]
fn left_and_right_switch_undo_while_the_toggle_has_the_focus() {
    let mut h = select();
    h.press(KeyCode::Tab);
    h.press(KeyCode::Right);
    assert!(h.text().contains(toggle_off().as_str()));
    h.press(KeyCode::Left);
    assert!(h.text().contains(toggle_on().as_str()));
}

#[test]
fn enter_on_the_list_still_starts_the_focused_variant() {
    let mut h = select();
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(
        h.app.board().session().map(|s| s.variant()),
        Some(Variant::ALL[0])
    );
}

#[test]
fn up_from_the_toggle_moves_into_the_list_from_below() {
    let mut h = select();
    h.press(KeyCode::Tab);
    h.press(KeyCode::Up);
    assert_eq!(
        focused(&mut h),
        Some(label_of(Variant::ALL[Variant::ALL.len() - 1]))
    );
}

#[test]
fn the_toggle_is_drawn_as_a_button_and_marked_only_while_focused() {
    let mut h = select();
    assert!(!h.text().contains("► u: Undo"));
    h.press(KeyCode::Tab);
    assert!(h.text().contains(&format!("► {}", toggle_on())));
    h.press(KeyCode::Tab);
    assert!(!h.text().contains("► u: Undo"));
    assert!(h.text().contains(toggle_on().as_str()));
}

#[test]
fn the_winnable_toggle_leaves_the_ring_when_the_picker_leads_to_a_seed() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h).as_deref(), Some(toggle_on().as_str()));
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h), Some(label_of(Variant::ALL[0])));
    h.press(KeyCode::BackTab);
    assert_eq!(focused(&mut h).as_deref(), Some(toggle_on().as_str()));
}

/// The first cell of `label`, and the cells the switches answer a click in: no blank one before it.
fn assert_only_drawn_cells_are_the_switch(h: &mut Harness, label: &str) {
    let (column, row) = h.find(label).expect("the switch is drawn");
    let before = h.app.settings().undo_allowed;
    for blank in 1..=4 {
        h.click(column - blank, row);
        assert_eq!(h.app.settings().undo_allowed, before, "{blank} before");
    }
    h.click(column, row);
    assert_ne!(h.app.settings().undo_allowed, before, "the first letter");
}

#[test]
fn the_blank_cells_of_a_hidden_key_are_no_part_of_the_switch() {
    let mut h = select();
    h.type_char('/');
    assert_eq!(h.find("u: Undo"), None);
    assert_only_drawn_cells_are_the_switch(&mut h, "Undo  ");
}

#[test]
fn under_the_quit_question_no_hint_of_the_game_list_names_a_key() {
    let fold = crate::i18n::t("menu.heading_hint").into_owned();
    let mut h = select();
    h.press(KeyCode::Up);
    let before = h.text();
    assert!(before.contains(&fold) && before.contains("u: Undo"));
    let open = h.lines();
    h.type_char('q');
    let text = h.text();
    assert!(!text.contains(&fold) && !text.contains("u: Undo"), "{text}");
    h.press(KeyCode::Esc);
    assert_eq!(h.lines(), open);
}
