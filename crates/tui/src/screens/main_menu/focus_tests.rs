//! Tab and Shift+Tab on the main menu: the items, the seed field and its two buttons.

use ratatui::crossterm::event::KeyCode;

use crate::action::Screen;
use crate::i18n::{Locale, t};
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN};
use crate::widgets::controls::keys::labelled;
use crate::widgets::focus::marked_text;

const FIRST: &str = "New game";
const SEED_ITEM: &str = "New game from seed";
const STATISTICS: &str = "Statistics";
const QUIT: &str = "Quit";

const CORNER_ROWS: usize = 3;

fn focused(h: &mut Harness) -> Option<String> {
    let lines = h.lines();
    let above_the_keys = CORNER_ROWS..lines.len() - 1;
    marked_text(lines.get(above_the_keys).unwrap_or_default(), "►")
}

fn selector_focused(h: &mut Harness) -> bool {
    focused(h).is_none()
        && Locale::offered()
            .iter()
            .any(|loc| h.text().contains(loc.own_name()))
}

/// The typing page of "New game from seed": the item, the first game, then "Type a seed".
fn seed_entry() -> Harness {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    h
}

#[test]
fn down_moves_the_focus_down_the_items() {
    let mut h = Harness::new();
    assert_eq!(focused(&mut h).as_deref(), Some(FIRST));
    h.press(KeyCode::Down);
    assert_eq!(focused(&mut h).as_deref(), Some(SEED_ITEM));
    h.press(KeyCode::Down);
    assert_eq!(focused(&mut h).as_deref(), Some(STATISTICS));
}

#[test]
fn up_from_first_menu_row_moves_focus_to_selector() {
    let mut h = Harness::new();
    assert_eq!(focused(&mut h).as_deref(), Some(FIRST));
    h.press(KeyCode::Up);
    assert!(selector_focused(&mut h));
    assert_eq!(focused(&mut h), None);
}

#[test]
fn up_from_resume_moves_focus_to_selector() {
    use crate::storage::{GameId, SavedGame};
    use oxysol_core::{Session, Variant};
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record: Session::new(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 1)
                .record(),
            elapsed_ms: 10_000,
            undo_allowed: true,
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, crate::test_support::TRUE_COLOR, 100, 30);
    assert!(
        focused(&mut h)
            .as_deref()
            .is_some_and(|l| l.starts_with("Resume:"))
    );
    h.press(KeyCode::Up);
    assert!(selector_focused(&mut h));
    assert_eq!(focused(&mut h), None);
}

#[test]
fn down_from_selector_returns_to_first_menu_row() {
    let mut h = Harness::new();
    h.press(KeyCode::Up);
    assert!(selector_focused(&mut h));
    h.press(KeyCode::Down);
    assert_eq!(focused(&mut h).as_deref(), Some(FIRST));
}

fn menu_without_banner() -> Harness {
    Harness::with(
        MemoryStorage {
            settings: Some(Settings {
                low_vision_offered: true,
                ..Settings::default()
            }),
            ..MemoryStorage::new()
        },
        crate::test_support::TRUE_COLOR,
        100,
        30,
    )
}

#[test]
fn up_from_selector_wraps_to_quit_when_banner_absent_or_banner_first() {
    let mut h = menu_without_banner();
    h.press(KeyCode::Up);
    assert!(selector_focused(&mut h));
    h.press(KeyCode::Up);
    assert_eq!(focused(&mut h).as_deref(), Some(QUIT));

    let mut fresh = Harness::new();
    fresh.press(KeyCode::Up);
    assert!(selector_focused(&mut fresh));
    fresh.press(KeyCode::Up);
    let yes = labelled("y", &t("menu.low_vision.yes"));
    assert!(
        focused(&mut fresh)
            .as_deref()
            .is_some_and(|text| text.starts_with(&format!("{yes} ◄")))
    );
    fresh.press(KeyCode::Up);
    assert_eq!(focused(&mut fresh).as_deref(), Some(QUIT));
}

const TAB_HINT: &str = "Tab: Language";
const TAB_BACK_HINT: &str = "Tab: Menu";

#[test]
fn tab_and_shift_tab_go_between_the_list_and_the_selector_and_keep_the_row() {
    for key in [KeyCode::Tab, KeyCode::BackTab] {
        let mut h = menu_without_banner();
        h.press(KeyCode::Down);
        h.press(KeyCode::Down);
        assert!(h.text().contains(TAB_HINT));
        h.press(key);
        assert!(selector_focused(&mut h), "{key:?}");
        assert!(!h.text().contains(TAB_HINT));
        assert!(h.text().contains(TAB_BACK_HINT));
        h.press(key);
        assert_eq!(focused(&mut h).as_deref(), Some(STATISTICS), "{key:?}");
        assert!(!h.text().contains(TAB_BACK_HINT));
    }
}

#[test]
fn the_tab_hint_shows_only_while_tab_goes_straight_to_the_language() {
    let mut h = Harness::new();
    assert!(!h.text().contains(TAB_HINT), "Tab goes to the offer first");
    h.press(KeyCode::Tab);
    let yes = labelled("y", &t("menu.low_vision.yes"));
    assert!(focused(&mut h).is_some_and(|text| text.starts_with(&format!("{yes} ◄"))));
    assert!(!h.text().contains(TAB_HINT));
    h.press(KeyCode::Tab);
    assert!(h.text().contains(TAB_HINT));
    h.press(KeyCode::Tab);
    assert!(selector_focused(&mut h));
    assert!(h.text().contains(TAB_BACK_HINT));
    h.press(KeyCode::Tab);
    assert!(
        focused(&mut h).is_some(),
        "Tab goes to the list, not to the offer"
    );
}

#[test]
fn enter_and_space_activate_the_focused() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.type_char(' ');
    assert_eq!(h.app.screen(), Screen::Stats);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Up);
    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
}

#[test]
fn the_marker_sits_directly_before_the_focused_label() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    let lines = h.lines();
    assert!(lines.iter().any(|line| line.contains("► Statistics")));
    let below = lines.get(CORNER_ROWS..).unwrap_or_default();
    assert_eq!(below.iter().filter(|line| line.contains('►')).count(), 1);
}

#[test]
fn down_reaches_every_item_of_the_menu_once() {
    let mut h = menu_without_banner();
    let mut seen = Vec::new();
    for _ in 0..8 {
        seen.extend(focused(&mut h));
        h.press(KeyCode::Down);
    }
    assert_eq!(seen.len(), 8, "{seen:?}");
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 8);
}

#[test]
fn tab_into_the_seed_entry_moves_from_the_field_to_the_buttons_and_back() {
    let mut h = seed_entry();
    assert!(focused(&mut h).is_some_and(|text| text.starts_with("[ _")));
    h.press(KeyCode::Tab);
    assert!(focused(&mut h).is_some_and(|text| text.starts_with("Continue ◄")));
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h).as_deref(), Some("Esc: Back ◄"));
    h.press(KeyCode::Tab);
    assert!(focused(&mut h).is_some_and(|text| text.starts_with("[ _")));
}

#[test]
fn shift_tab_from_the_field_wraps_to_back() {
    let mut h = seed_entry();
    h.press(KeyCode::BackTab);
    assert_eq!(focused(&mut h).as_deref(), Some("Esc: Back ◄"));
}

#[test]
fn typed_digits_go_to_the_field_only_while_it_has_the_focus() {
    let mut h = seed_entry();
    h.type_char('4');
    h.type_char('2');
    assert!(h.text().contains("[ 42_"));
    h.press(KeyCode::Tab);
    h.type_char('9');
    assert!(h.text().contains("[ 42 "));
    assert!(!h.text().contains("429"));
    h.press(KeyCode::BackTab);
    h.type_char('9');
    assert!(h.text().contains("[ 429_"));
    h.press(KeyCode::Delete);
    assert!(h.text().contains("[ 429_"));
    h.press(KeyCode::Left);
    h.press(KeyCode::Delete);
    assert!(h.text().contains("[ 42_"));
    h.press(KeyCode::Backspace);
    assert!(h.text().contains("[ 4_"));
}

#[test]
fn enter_on_continue_deals_the_typed_seed_of_the_chosen_game() {
    let mut h = seed_entry();
    for digit in "771".chars() {
        h.type_char(digit);
    }
    h.press(KeyCode::Tab);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.seed()), Some(771));
}

#[test]
fn space_presses_the_focused_continue_button() {
    let mut h = seed_entry();
    h.type_char('5');
    h.press(KeyCode::Tab);
    h.type_char(' ');
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.seed()), Some(5));
}

#[test]
fn back_on_the_typing_page_returns_to_the_options_then_to_the_items() {
    let mut h = seed_entry();
    h.press(KeyCode::Tab);
    h.press(KeyCode::Tab);
    h.press(KeyCode::Enter);
    assert!(h.text().contains("Difficulty levels"));
    assert_eq!(h.app.screen(), Screen::MainMenu);
    h.press(KeyCode::Esc);
    assert!(h.text().contains("choose a game"));
    h.press(KeyCode::Esc);
    assert!(h.text().contains(STATISTICS));
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn left_and_right_switch_between_the_two_buttons() {
    let mut h = seed_entry();
    h.press(KeyCode::Tab);
    h.press(KeyCode::Right);
    assert_eq!(focused(&mut h).as_deref(), Some("Esc: Back ◄"));
    h.press(KeyCode::Left);
    assert!(focused(&mut h).is_some_and(|text| text.starts_with("Continue ◄")));
}

#[test]
fn the_seed_entry_marks_its_focus_in_ascii_and_in_polish() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale: Locale::PlPl,
            ..Settings::for_caps(&PLAIN)
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, PLAIN, 100, 30);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    assert!(h.text().contains("> [ _"));
    h.press(KeyCode::Tab);
    let continue_label = crate::i18n::t("menu.seed.continue").into_owned();
    assert!(h.text().contains(&format!("> {continue_label} <")));
    assert!(!h.text().contains('►'));
}
