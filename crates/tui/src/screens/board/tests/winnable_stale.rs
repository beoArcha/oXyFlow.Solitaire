//! The winnable check when the game moves on: what clears an answer, an answer that arrives with
//! the input that leaves its position, a won game, and what the status line says when nothing is
//! being checked.

use oxysol_core::Variant;
use ratatui::crossterm::event::KeyCode;

use super::finish::{KLONDIKE, KLONDIKE_SEED, at_forced_win, is_won};
use super::moves_made;
use super::winnable::{
    HERE_NO, SEED, STANDARD, ask_after_a_move, crowded, game, positions_asked, status,
};
use crate::action::{BoardCommand, BoardInput, Screen};
use crate::i18n::Locale;
use crate::input::Input;
use crate::screens::Effect;
use crate::solver::{Answer, DealCheck, Proof};
use crate::test_support::Harness;

fn answered(h: &mut Harness) {
    h.send(Input::Tick);
    assert_ne!(h.app.board().here(), DealCheck::Unchecked);
}

fn forgotten(h: &mut Harness, after: &str) {
    assert_eq!(h.app.board().here(), DealCheck::Unchecked, "after {after}");
    assert!(!h.text().contains("From here"), "after {after}");
}

fn start(variant: Variant, seed: u64) -> Effect {
    Effect::Start {
        variant,
        seed: Some(seed),
        undo_allowed: true,
    }
}

#[test]
fn a_redo_and_a_resume_clear_the_answer() {
    let mut h = game(Proof::Winnable, Proof::Unwinnable, STANDARD);
    h.type_char('s');
    h.type_char('s');
    h.type_char('u');
    h.type_char('w');
    answered(&mut h);
    h.type_char('r');
    forgotten(&mut h, "redo");

    h.type_char('w');
    answered(&mut h);
    h.app.apply(Effect::Goto(Screen::MainMenu));
    h.app.apply(Effect::Resume);
    forgotten(&mut h, "resume");
}

#[test]
fn a_game_started_or_restarted_at_the_same_position_clears_the_answer() {
    let mut h = game(Proof::Winnable, Proof::Unwinnable, STANDARD);
    h.type_char('w');
    answered(&mut h);
    h.app.apply(start(KLONDIKE, SEED));
    forgotten(&mut h, "a new game of the same seed");

    h.send(Input::Tick);
    h.type_char('w');
    answered(&mut h);
    h.app.apply(Effect::Restart);
    forgotten(&mut h, "a restart before the first move");
}

#[test]
fn a_new_game_while_an_answer_is_shown_clears_it() {
    let mut h = game(Proof::Winnable, Proof::Unwinnable, STANDARD);
    ask_after_a_move(&mut h);
    answered(&mut h);
    assert!(h.text().contains(HERE_NO));
    h.app
        .apply(Effect::GiveUp(Box::new(start(KLONDIKE, SEED + 1))));
    forgotten(&mut h, "a new game");
}

#[test]
fn the_auto_finish_clears_the_answer_with_its_first_move() {
    let (mut h, base, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, true);
    h.solver.borrow_mut().position_proof = Some(Proof::Winnable);
    h.send(Input::Tick);
    h.app.apply(Effect::Winnable);
    answered(&mut h);
    assert_eq!(moves_made(&h), base);
    h.advance(1);
    assert!(moves_made(&h) > base, "the finish moves on its own");
    forgotten(&mut h, "auto-finish");
}

#[test]
fn a_won_game_refuses_with_no_query_and_an_inactive_entry() {
    let (mut h, _, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, false);
    h.send(Input::Tick);
    h.type_char('f');
    assert!(is_won(&h));
    h.press(KeyCode::Esc);
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    let asked = h.solver.borrow().submitted.len();
    h.type_char('w');
    assert_eq!(h.solver.borrow().submitted.len(), asked);
    assert_eq!(status(&h), Some("board.status.winnable_off"));
    let active =
        h.app.board().move_entries().iter().any(|entry| {
            entry.action == BoardInput::Command(BoardCommand::Winnable) && entry.active
        });
    assert!(!active);
}

/// A game with a known, unproven deal and a ready answer for its position that the next input
/// will read.
fn with_a_ready_answer() -> Harness {
    let mut h = game(Proof::Unknown, Proof::Winnable, STANDARD);
    h.solver.borrow_mut().held = true;
    ask_after_a_move(&mut h);
    h.solver.borrow_mut().release(1);
    h
}

#[test]
fn an_answer_ready_at_the_input_that_moves_is_not_given_to_the_new_position() {
    let mut h = with_a_ready_answer();
    h.type_char('s');
    forgotten(&mut h, "the move");
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Unknown));
    assert_eq!(status(&h), Some("board.status.dealt"));
}

#[test]
fn an_answer_ready_when_another_game_starts_is_not_given_to_it() {
    let mut h = with_a_ready_answer();
    h.app
        .apply(Effect::GiveUp(Box::new(start(KLONDIKE, SEED + 1))));
    h.send(Input::Tick);
    forgotten(&mut h, "the new game");
    assert_ne!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
    let proven = h
        .storage
        .borrow()
        .history
        .iter()
        .any(|row| row.proof == Some(Proof::Winnable));
    assert!(!proven);
}

#[test]
fn nothing_to_check_tells_the_answer_and_not_that_it_is_checking() {
    let mut moved = crowded(Locale::EnUs, Proof::Unwinnable, Proof::Winnable);
    ask_after_a_move(&mut moved);
    assert_eq!(positions_asked(&moved), 0);
    assert_eq!(status(&moved), Some("board.status.winnable_here_no"));

    let mut at_deal = crowded(Locale::EnUs, Proof::Unwinnable, Proof::Winnable);
    at_deal.type_char('w');
    assert_ne!(status(&at_deal), Some("board.status.winnable_asked"));
}

#[test]
fn a_deal_proved_unwinnable_settles_a_position_left_unknown_and_says_so() {
    let mut h = game(Proof::Unwinnable, Proof::Unknown, STANDARD);
    h.solver.borrow_mut().held = true;
    h.app.apply(start(KLONDIKE, SEED));
    ask_after_a_move(&mut h);
    let id = h.solver.borrow().submitted.last().map(|query| query.id);
    if let Some(id) = id {
        h.solver.borrow_mut().deliver(Answer {
            proof: Proof::Unknown,
            ..Answer::unknown(id)
        });
    }
    h.send(Input::Tick);
    assert_eq!(h.app.board().here(), DealCheck::Known(Proof::Unknown));
    h.solver.borrow_mut().release(1);
    h.send(Input::Tick);
    assert_eq!(h.app.board().here(), DealCheck::Known(Proof::Unwinnable));
    assert!(h.text().contains(HERE_NO));
}

#[test]
fn the_checking_note_stays_while_the_position_is_still_being_checked() {
    let mut h = crowded(Locale::EnUs, Proof::Winnable, Proof::Winnable);
    h.solver.borrow_mut().held = true;
    h.app.apply(start(KLONDIKE, SEED));
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED),
        undo_allowed: false,
    });
    ask_after_a_move(&mut h);
    assert_eq!(status(&h), Some("board.status.winnable_asked"));
    h.solver.borrow_mut().release(1);
    h.send(Input::Tick);
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
    assert_eq!(status(&h), Some("board.status.winnable_asked"));
}

#[test]
fn a_stopped_position_answer_stores_no_proof_and_is_not_shown() {
    let mut h = game(Proof::Unknown, Proof::Winnable, STANDARD);
    h.solver.borrow_mut().held = true;
    ask_after_a_move(&mut h);
    let id = h.solver.borrow().submitted.last().map(|query| query.id);
    if let Some(id) = id {
        h.solver.borrow_mut().deliver(Answer {
            stopped: true,
            ..Answer::unknown(id)
        });
    }
    h.send(Input::Tick);
    assert_eq!(h.app.board().here(), DealCheck::Checking);
    let text = h.text();
    assert!(
        text.contains("From here:") && text.contains("checking..."),
        "{text}"
    );
    assert!(!h.text().contains("From here: ? unknown"));
}
