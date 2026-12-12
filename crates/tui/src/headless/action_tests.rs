//! Tests of opening a screen entry by its id (O-165).

use oxysol_core::{FreeCellRules, Session, Variant};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Headless, HeadlessConfig};
use crate::app::snapshot::{MENU_ITEM_TARGET, ScreenKind, UiSnapshot};
use crate::input::Input;
use crate::screens::settings::tabs::Tab;
use crate::storage::{GameId, SavedGame};

fn saved_game() -> SavedGame {
    SavedGame {
        id: GameId(1),
        record: Session::new(Variant::FreeCell(FreeCellRules::Classic), 5).record(),
        elapsed_ms: 1_000,
        undo_allowed: true,
    }
}

fn menu(saved: bool) -> Headless {
    Headless::new(HeadlessConfig {
        saved: saved.then(saved_game),
        ..HeadlessConfig::default()
    })
    .unwrap()
}

fn settings() -> Headless {
    let mut session = menu(false);
    session.open_action("settings").unwrap();
    session
}

fn on_item_page(snapshot: &UiSnapshot) -> bool {
    snapshot.screen == ScreenKind::MainMenu
        && snapshot.mode.as_deref() == Some("items")
        && snapshot
            .focus
            .as_ref()
            .is_some_and(|focus| focus.target == MENU_ITEM_TARGET)
}

#[test]
fn the_menu_lists_every_id_and_resume_waits_for_a_saved_game() {
    let without = menu(false).snapshot();
    let actions = without.actions.unwrap_or_default();
    let ids: Vec<&str> = actions.iter().map(|action| action.id.as_str()).collect();
    assert_eq!(ids[0], "resume");
    assert!(!actions[0].available);
    assert_eq!(ids.len(), 9);
    assert!(actions[1..].iter().all(|action| action.available));
    assert_eq!(ids[5], "settings");

    let with = menu(true).snapshot();
    assert!(
        with.actions
            .unwrap_or_default()
            .iter()
            .all(|action| action.available)
    );
}

#[test]
fn an_unknown_id_names_the_screen_and_the_ids_that_work() {
    let mut session = menu(false);
    let error = session.open_action("stat").unwrap_err();
    assert_eq!(session.frame_id(), 0, "an unknown id presses nothing");
    let text = error.to_string();
    assert!(
        text.contains("unknown action `stat` on the main menu"),
        "{text}"
    );
    assert!(text.contains("settings"), "{text}");
    assert!(text.contains("new_game_from_seed"), "{text}");
    assert!(
        !text.contains("resume"),
        "an unavailable id is not offered: {text}"
    );
}

#[test]
fn resume_is_unavailable_without_a_saved_game_and_opens_the_board_with_one() {
    let mut without = menu(false);
    let error = without.open_action("resume").unwrap_err();
    assert_eq!(
        error.to_string(),
        "action `resume` is not available on the main menu now"
    );
    assert_eq!(without.frame_id(), 0);

    let mut with = menu(true);
    with.open_action("resume").unwrap();
    assert_eq!(with.snapshot().screen, ScreenKind::Board);
}

#[test]
fn the_path_to_an_entry_is_as_long_as_the_list_says() {
    let mut without = menu(false);
    without.open_action("settings").unwrap();
    assert_eq!(without.snapshot().screen, ScreenKind::Settings);
    assert_eq!(without.frame_id(), 5, "four Downs and Enter");

    let mut with = menu(true);
    with.open_action("settings").unwrap();
    assert_eq!(with.snapshot().screen, ScreenKind::Settings);
    assert_eq!(with.frame_id(), 6, "Resume pushes Settings one row down");
}

#[test]
fn every_entry_leaves_the_item_page() {
    let ids: Vec<String> = menu(false)
        .snapshot()
        .actions
        .unwrap_or_default()
        .into_iter()
        .filter(|action| action.available)
        .map(|action| action.id)
        .collect();
    for id in ids {
        let mut session = menu(false);
        session.open_action(&id).unwrap_or_else(|error| {
            panic!("{id} did not open: {error}");
        });
        assert!(!on_item_page(&session.snapshot()), "{id}");
        assert!(session.frame_id() > 0, "{id}");
    }
}

#[test]
fn a_settings_tab_is_reached_from_any_tab_and_wraps() {
    let mut session = settings();
    for tab in Tab::ALL {
        session.open_action(tab.id()).unwrap();
        assert_eq!(session.snapshot().mode.as_deref(), Some(tab.id()));
    }
    session.open_action(Tab::Sound.id()).unwrap();
    session.open_action(Tab::Popular.id()).unwrap();
    assert_eq!(session.snapshot().mode.as_deref(), Some("popular"));
}

#[test]
fn an_unknown_tab_names_the_tabs_of_the_settings() {
    let mut session = settings();
    let error = session.open_action("history").unwrap_err();
    let text = error.to_string();
    assert!(
        text.contains("unknown action `history` on the settings screen"),
        "{text}"
    );
    assert!(
        text.contains("popular, cards, screen, sound, gameplay"),
        "{text}"
    );
}

#[test]
fn the_language_selector_holds_the_keys_so_nothing_is_pressed() {
    let mut session = menu(false);
    session
        .step(Input::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)))
        .unwrap();
    assert_eq!(
        session.snapshot().focus.map(|focus| focus.target),
        Some("language_selector".to_owned())
    );
    let pressed = session.frame_id();
    let error = session.open_action("settings").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the main menu does not have the keys for its entries in this state"
    );
    assert_eq!(session.frame_id(), pressed, "nothing is pressed");
}

#[test]
fn a_window_over_the_menu_holds_the_keys_too() {
    let mut session = menu(false);
    session
        .step(Input::Key(KeyEvent::new(
            KeyCode::Char('?'),
            KeyModifiers::NONE,
        )))
        .unwrap();
    assert!(session.snapshot().active_overlay.is_some());
    let pressed = session.frame_id();
    assert!(session.open_action("settings").is_err());
    assert_eq!(session.frame_id(), pressed);
}

#[test]
fn the_board_offers_no_ids() {
    let mut session = menu(false);
    session.start_game(Variant::Golf, None, true);
    let error = session.open_action("settings").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the board offers no action ids in this state"
    );
}
