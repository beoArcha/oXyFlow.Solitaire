//! A table of Spider with one suit that makes the solver search twice.

use oxysol_core::{Card, CardId, PileRef, PileSnapshot, Rank, Suit, TableCard};

const RUNS_HOME: u8 = 5;
/// A lost table of Spider with one suit, [`RUNS_HOME`] runs home: the ranks from the ace, 1,
/// of the stock, its next card last, and of the columns. Both searches are exhausted after a few
/// positions, but each reserves its visited set for the whole budget left to it, so two sets at
/// once would still take twice the memory.
const LOST_STOCK: [usize; 10] = [11, 11, 13, 4, 13, 2, 2, 11, 6, 4];
const LOST_COLUMNS: [&[usize]; 10] = [
    &[5, 6, 5],
    &[9, 7, 12],
    &[10, 4, 12, 10, 9, 8],
    &[7, 5],
    &[1, 12],
    &[3],
    &[9, 1],
    &[6, 13, 1, 8],
    &[7, 3, 3, 10],
    &[2, 8],
];

fn spades(pile: PileRef, ranks: &[usize], face_up: bool) -> PileSnapshot {
    let card = |&rank: &usize| TableCard {
        card: Card {
            id: CardId(0),
            suit: Suit::Spades,
            rank: Rank::ALL[rank - 1],
        },
        face_up,
    };
    PileSnapshot {
        pile,
        cards: ranks.iter().map(card).collect(),
    }
}

pub fn lost_spider_table() -> Vec<PileSnapshot> {
    let run: Vec<usize> = (1..=Rank::ALL.len()).rev().collect();
    let home = (0..RUNS_HOME).map(|i| spades(PileRef::Foundation(i), &run, true));
    let mut piles: Vec<PileSnapshot> = home.collect();
    piles.push(spades(PileRef::Stock, &LOST_STOCK, false));
    let columns = (0..).zip(LOST_COLUMNS);
    piles.extend(columns.map(|(at, ranks)| spades(PileRef::Tableau(at), ranks, true)));
    piles
}
