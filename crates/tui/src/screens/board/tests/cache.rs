//! The board asks the session for the hint and the legal moves; the session answers from its cache
//! until the position changes, so redrawing changes nothing and no position walks in a circle.

use oxysol_core::{DrawCount, Move, Session, Variant};

use super::*;
use crate::action::{BoardCommand, BoardInput};
use crate::screens::board::status;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SEED: u64 = 2;

fn row(h: &mut Harness, prefix: &str) -> String {
    h.lines()
        .into_iter()
        .map(|line| line.trim().to_owned())
        .find(|line| line.starts_with(prefix))
        .unwrap_or_default()
}

fn usable(h: &Harness) -> Vec<BoardInput> {
    board(h).guidance().map_or_else(Vec::new, |g| g.usable)
}

fn hint_offered(h: &Harness) -> bool {
    usable(h).contains(&BoardInput::Command(BoardCommand::Hint))
}

fn stock_len(session: &Session) -> usize {
    session
        .game()
        .piles()
        .iter()
        .find(|pile| pile.pile == PileRef::Stock)
        .map_or(0, |pile| pile.cards.len())
}

#[test]
fn drawing_the_board_again_keeps_the_same_answers() {
    let mut h = start(KLONDIKE, 5);
    let now = row(&mut h, "Now:");
    let possible = row(&mut h, "Do:");
    let offered = hint_offered(&h);
    let hint = session(&h).hint();
    for _ in 0..3 {
        assert_eq!(row(&mut h, "Now:"), now);
        assert_eq!(row(&mut h, "Do:"), possible);
        assert_eq!(hint_offered(&h), offered);
        assert_eq!(session(&h).hint(), hint);
    }
}

#[test]
fn a_full_stock_round_leaves_no_hint_until_an_undo() {
    let fresh = Session::new(KLONDIKE, SEED);
    let moves = vec![Move::Stock; stock_len(&fresh) + 1];
    let mut h = resumed(KLONDIKE, SEED, &moves);

    assert!(!hint_offered(&h), "the deal position is a repeat");
    h.type_char('h');
    assert_eq!(status(&h), Some(status::NO_HINT));
    assert_eq!(session(&h).hint(), None);
    assert!(!hint_offered(&h));

    h.type_char('u');
    assert!(session(&h).hint().is_some());
    assert!(hint_offered(&h), "the undone position is new again");
}
