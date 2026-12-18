//! Shared helpers for the FreeCell tests. Cards are written as `"AS"`, `"10H"`, `"KD"`.

mod bakers_game;
mod capacity;
mod cells;
mod deal;
mod eight_off_seahaven;
mod finish;
mod hints;
mod legal;
mod rules;
mod stock;

use super::FreeCell;
use crate::card::{Card, Suit};
use crate::game::{FreeCellCells, FreeCellRules, Game, GameOptions, HintKnowledge, Variant};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::test_support::cards;

const RANKS: [&str; 13] = [
    "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
];
const SUITS: &str = "CDHS";

fn code(card: &Card) -> String {
    let index = Suit::ALL.iter().position(|s| *s == card.suit).unwrap();
    let suit = SUITS.chars().nth(index).unwrap();
    format!("{}{}", RANKS[usize::from(card.rank.index())], suit)
}

fn table() -> FreeCell {
    FreeCell::empty(FreeCellRules::Classic, FreeCellCells::Four.count())
}

fn table_with(rules: FreeCellRules, cells: FreeCellCells) -> FreeCell {
    FreeCell::empty(rules, cells.count())
}

fn table_rules(rules: FreeCellRules) -> FreeCell {
    FreeCell::empty(rules, rules.cell_count(GameOptions::DEFAULT))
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

fn assert_rejected(game: &FreeCell, mv: Move, error: MoveError) {
    let mut copy = game.clone();
    assert_eq!(copy.apply(mv), Err(error), "{mv:?}");
    assert_eq!(copy.piles(), game.piles(), "{mv:?} changed the state");
    assert!(!game.legal_moves().contains(&mv), "{mv:?} listed as legal");
}

fn assert_accepted(game: &mut FreeCell, mv: Move) {
    assert!(
        game.legal_moves().contains(&mv),
        "{mv:?} not listed as legal"
    );
    assert_eq!(game.apply(mv), Ok(()), "{mv:?}");
}

fn cards_of(game: &FreeCell, pile: PileRef) -> Vec<Card> {
    let snapshot = game.piles().into_iter().find(|p| p.pile == pile).unwrap();
    snapshot.cards.iter().map(|c| c.card).collect()
}

fn full_foundations(game: &mut FreeCell) {
    for (index, suit) in SUITS.chars().enumerate() {
        let codes: Vec<String> = RANKS.iter().map(|r| format!("{r}{suit}")).collect();
        game.foundations[index] = cards(&codes.join(" "));
    }
}
