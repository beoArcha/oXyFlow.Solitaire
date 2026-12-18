//! Shared helpers for the TriPeaks tests. Cards are written as `"AS"`, `"10H"`, `"KD"`.

mod deal;
mod finish;
mod hints;
mod no_wrap;
mod rules;

use super::{ROW_LENS, ROWS, TriPeaks};
use crate::card::Card;
use crate::game::{Game, HintKnowledge};
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, TableCard};
use crate::test_support::{card, cards};

fn empty_game(waste: &str, stock: &str) -> TriPeaks {
    TriPeaks {
        wrap: true,
        rows: std::array::from_fn(|row| vec![None; ROW_LENS[row]]),
        stock: cards(stock),
        waste: cards(waste),
    }
}

fn put(game: &mut TriPeaks, row: usize, index: usize, code: &str, face_up: bool) {
    assert!(row < ROWS && index < ROW_LENS[row]);
    game.rows[row][index] = Some(TableCard {
        card: card(code),
        face_up,
    });
}

fn peak(row: u8, index: u8) -> PileRef {
    PileRef::Pyramid { row, index }
}

fn play(row: u8, index: u8) -> Move {
    Move::Transfer {
        from: peak(row, index),
        to: PileRef::Waste,
        count: 1,
    }
}

fn assert_rejected(game: &TriPeaks, mv: Move, error: MoveError) {
    let mut copy = game.clone();
    assert_eq!(copy.apply(mv), Err(error), "{mv:?}");
    assert_eq!(copy.piles(), game.piles(), "{mv:?} changed the state");
    assert!(!game.legal_moves().contains(&mv), "{mv:?} listed as legal");
}

fn assert_accepted(game: &mut TriPeaks, mv: Move) {
    assert!(
        game.legal_moves().contains(&mv),
        "{mv:?} not listed as legal"
    );
    assert_eq!(game.apply(mv), Ok(()), "{mv:?}");
}

fn cards_of(game: &TriPeaks, pile: PileRef) -> Vec<Card> {
    let snapshot = game.piles().into_iter().find(|p| p.pile == pile).unwrap();
    snapshot.cards.iter().map(|c| c.card).collect()
}
