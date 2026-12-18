//! Shared helpers for the Scorpion tests. Cards are written as `"AS"`, `"10H"`, `"KD"`.

mod deal;
mod finish;
mod hints;
mod reserve;
mod rules;

use super::{Column, Scorpion};
use crate::card::Card;
use crate::game::{Game, HintKnowledge, ScorpionRules};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::test_support::cards;

const FAMILY: [ScorpionRules; 3] = [
    ScorpionRules::Classic,
    ScorpionRules::Wasp,
    ScorpionRules::ThreeBlindMice,
];

const SPADES_RUN: &str = "KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S AS";
const HEARTS_RUN: &str = "KH QH JH 10H 9H 8H 7H 6H 5H 4H 3H 2H AH";
const CLUBS_RUN: &str = "KC QC JC 10C 9C 8C 7C 6C 5C 4C 3C 2C AC";
const DIAMONDS_RUN: &str = "KD QD JD 10D 9D 8D 7D 6D 5D 4D 3D 2D AD";

fn column(down: &str, up: &str) -> Column {
    Column {
        down: cards(down),
        up: cards(up),
    }
}

fn table(rules: ScorpionRules) -> Scorpion {
    Scorpion::empty(rules)
}

fn transfer(from: PileRef, to: PileRef, count: u8) -> Move {
    Move::Transfer { from, to, count }
}

fn tab(index: u8) -> PileRef {
    PileRef::Tableau(index)
}

fn cell(index: u8) -> PileRef {
    PileRef::Cell(index)
}

fn found(index: u8) -> PileRef {
    PileRef::Foundation(index)
}

fn assert_rejected(game: &Scorpion, mv: Move, error: MoveError) {
    let mut copy = game.clone();
    assert_eq!(copy.apply(mv), Err(error), "{mv:?}");
    assert_eq!(copy.piles(), game.piles(), "{mv:?} changed the state");
    assert!(!game.legal_moves().contains(&mv), "{mv:?} listed as legal");
}

fn assert_accepted(game: &mut Scorpion, mv: Move) {
    assert!(
        game.legal_moves().contains(&mv),
        "{mv:?} not listed as legal"
    );
    assert_eq!(game.apply(mv), Ok(()), "{mv:?}");
}

fn cards_of(game: &Scorpion, pile: PileRef) -> Vec<Card> {
    let snapshot = game.piles().into_iter().find(|p| p.pile == pile).unwrap();
    snapshot.cards.iter().map(|c| c.card).collect()
}

fn face_up_of(game: &Scorpion, pile: PileRef) -> Vec<bool> {
    let snapshot = game.piles().into_iter().find(|p| p.pile == pile).unwrap();
    snapshot.cards.iter().map(|c| c.face_up).collect()
}
