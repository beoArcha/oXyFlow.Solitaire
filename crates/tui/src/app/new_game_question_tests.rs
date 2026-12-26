//! The question before a new game gives up an unfinished one: every way to a new game asks it once a
//! move was made, and none asks when there is nothing to lose.

use oxysol_core::{DrawCount, Move, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::Modal;
use crate::action::Screen;
use crate::effect::Effect;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, Outcome, SavedGame};
use crate::test_support::Harness;
use crate::widgets::overlay::TextDialog;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SAVED_SEED: u64 = 9;
const PLAYED_SEED: u64 = 30;
const SAVED_QUESTION: &str = "menu.confirm.start_over_saved";
const BOARD_QUESTION: &str = "board.confirm.new_game";

/// The options of the seed screen below "type a seed", by their distance from it.
const PLAYED_SEEDS: usize = 1;
const RANDOM_REPLAY: usize = 2;
const LEVELS: usize = 3;

/// A saved Klondike with `moves` turns of the stock, and an older finished game in the history.
fn saved(moves: usize) -> MemoryStorage {
    let mut session = Session::new(KLONDIKE, SAVED_SEED);
    for _ in 0..moves {
        assert_eq!(session.apply(Move::Stock), Ok(()));
    }
    MemoryStorage {
        game: Some(SavedGame {
            id: GameId(2),
            record: session.record(),
            elapsed_ms: 4_000,
            undo_allowed: true,
        }),
        history: vec![
            HistoryRow::finished(1, KLONDIKE, PLAYED_SEED, Outcome::Won, 60_000),
            HistoryRow::open(2, KLONDIKE, SAVED_SEED),
        ],
        ..MemoryStorage::new()
    }
}

fn harness(moves: usize) -> Harness {
    Harness::starting_with(saved(moves), None, None, None)
}

fn question(h: &Harness) -> Option<&'static str> {
    match h.app.modal() {
        Some(Modal::Text(TextDialog::Confirm { prompt, .. })) => Some(prompt),
        _ => None,
    }
}

fn from_the_game_list(h: &mut Harness) {
    h.open_menu_entry("new_game");
    h.press(KeyCode::Enter);
}

fn seed_option(h: &mut Harness, steps: usize) {
    h.open_menu_entry("new_game_from_seed");
    h.press(KeyCode::Enter);
    for _ in 0..steps {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
}

fn from_a_typed_seed(h: &mut Harness) {
    seed_option(h, 0);
    h.type_char('7');
    h.press(KeyCode::Enter);
}

fn from_the_played_seeds(h: &mut Harness) {
    seed_option(h, PLAYED_SEEDS);
    h.press(KeyCode::Enter);
}

fn from_a_random_replay(h: &mut Harness) {
    seed_option(h, RANDOM_REPLAY);
}

fn from_a_level(h: &mut Harness) {
    seed_option(h, LEVELS);
    h.press(KeyCode::Enter);
}

fn from_the_statistics(h: &mut Harness) {
    h.open_menu_entry("stats");
    h.press(KeyCode::Enter);
}

type Way = (&'static str, fn(&mut Harness));

const WAYS: [Way; 6] = [
    ("game list", from_the_game_list),
    ("typed seed", from_a_typed_seed),
    ("played seeds", from_the_played_seeds),
    ("random replay", from_a_random_replay),
    ("levels", from_a_level),
    ("statistics", from_the_statistics),
];

#[test]
fn every_way_to_a_new_game_asks_before_it_gives_up_the_saved_game() {
    for (name, go) in WAYS {
        for no in [KeyCode::Enter, KeyCode::Esc] {
            let mut h = harness(1);
            go(&mut h);
            assert_eq!(question(&h), Some(SAVED_QUESTION), "{name}");
            assert_eq!(h.storage.borrow().history.len(), 2, "{name}");

            h.press(no);
            assert!(h.app.modal().is_none(), "{name}");
            assert_ne!(h.app.screen(), Screen::Board, "{name}");
            let kept = h.storage.borrow().game.as_ref().map(|game| game.id);
            assert_eq!(kept, Some(GameId(2)), "{name}: No keeps the saved game");
            assert_eq!(h.storage.borrow().history[1].finished, None, "{name}");
        }

        let mut h = harness(1);
        go(&mut h);
        h.press(KeyCode::Left);
        h.press(KeyCode::Enter);
        assert!(h.app.modal().is_none(), "{name}: the question comes once");
        assert_eq!(h.app.screen(), Screen::Board, "{name}");
        assert_eq!(
            h.storage.borrow().history[1].finished,
            Some((Outcome::Abandoned, 4_000)),
            "{name}"
        );
        assert_eq!(h.storage.borrow().history.len(), 3, "{name}");
    }
}

#[test]
fn a_saved_game_without_a_move_is_replaced_without_a_question() {
    for (name, go) in WAYS {
        let mut h = harness(0);
        go(&mut h);
        assert!(h.app.modal().is_none(), "{name}");
        assert_eq!(h.app.screen(), Screen::Board, "{name}");
        assert_eq!(h.storage.borrow().history.len(), 3, "{name}");
    }
}

#[test]
fn a_click_in_the_game_list_asks_too() {
    let mut h = harness(1);
    h.open_menu_entry("new_game");
    let Some((column, row)) = h.find("Klondike, Draw 3") else {
        unreachable!("the game list shows Klondike");
    };
    h.click(column, row);
    assert_eq!(question(&h), Some(SAVED_QUESTION));
    assert_eq!(h.storage.borrow().history.len(), 2);
}

#[test]
fn leaving_the_board_for_another_game_asks_too() {
    let mut h = harness(0);
    h.app.apply(Effect::Resume);
    h.type_char('s');
    h.type_char('m');
    from_the_game_list(&mut h);
    assert_eq!(question(&h), Some(SAVED_QUESTION));
}

#[test]
fn n_and_restart_on_the_board_ask_only_once_a_move_was_made() {
    for (key, prompt) in [('n', BOARD_QUESTION), ('R', "board.confirm.restart")] {
        let mut h = harness(0);
        h.app.apply(Effect::Resume);
        h.type_char(key);
        assert!(h.app.modal().is_none(), "{key}: nothing to lose");
        assert_eq!(h.app.screen(), Screen::Board, "{key}");
        h.type_char('s');
        h.type_char(key);
        assert_eq!(question(&h), Some(prompt), "{key}");
    }
}

#[test]
fn restart_in_the_pause_dialog_asks_only_once_a_move_was_made() {
    let mut h = harness(0);
    h.app.apply(Effect::Resume);
    let restart = |h: &mut Harness| {
        h.type_char('p');
        h.press(KeyCode::Tab);
        h.press(KeyCode::Enter);
    };
    restart(&mut h);
    assert!(h.app.modal().is_none());
    h.type_char('s');
    restart(&mut h);
    assert_eq!(question(&h), Some("board.confirm.restart"));
}

#[test]
fn yes_to_the_board_question_deals_a_fresh_game() {
    let mut h = harness(1);
    h.app.apply(Effect::Resume);
    h.type_char('n');
    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    let session = h.app.board().session();
    assert_eq!(session.map(Session::moves_made), Some(0));
    assert_ne!(session.map(Session::seed), Some(SAVED_SEED));
}
