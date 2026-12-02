//! Helpers for the core unit tests: cards written as text, the move canonicalization the solver
//! tests compare their model against, and the checks the deal tests share.

use crate::card::{Card, CardId, Rank, Suit};
use crate::games::index_ref;
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot, TableCard};

const RANKS: [&str; 13] = [
    "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
];
const SUITS: &str = "CDHS";

/// The card a code names: a rank code and a suit letter, as in `"AS"`, `"10H"` or `"KD"`.
pub(crate) fn card(code: &str) -> Card {
    let (rank, suit) = code.split_at(code.len() - 1);
    let rank_index = RANKS.iter().position(|r| *r == rank).unwrap();
    let suit_index = SUITS.find(suit).unwrap();
    Card {
        id: CardId(u16::try_from(suit_index * 13 + rank_index).unwrap()),
        suit: Suit::ALL[suit_index],
        rank: Rank::ALL[rank_index],
    }
}

/// The cards of a whitespace-separated code list, in that order.
pub(crate) fn cards(codes: &str) -> Vec<Card> {
    codes.split_whitespace().map(card).collect()
}

/// `mv` with its destination written the way a solver model writes it: any foundation becomes
/// foundation 0, a card that fills an empty column goes to the first empty column of `columns`
/// (the length of every column), and a card moved to a cell goes to `free_cell`, the first free one
/// (`0` when every cell is taken). Only FreeCell has cells.
pub(crate) fn normalized(mv: Move, columns: &[usize], free_cell: Option<usize>) -> Move {
    let Move::Transfer { from, to, count } = mv else {
        return mv;
    };
    let to = match to {
        PileRef::Foundation(_) => PileRef::Foundation(0),
        PileRef::Cell(_) => PileRef::Cell(index_ref(free_cell.unwrap_or(0))),
        PileRef::Tableau(column) if columns.get(usize::from(column)) == Some(&0) => {
            let first = columns.iter().position(|&len| len == 0).unwrap_or(0);
            PileRef::Tableau(index_ref(first))
        }
        other => other,
    };
    Move::Transfer { from, to, count }
}

/// The number of cards in `pile`, or zero when the deal has no such pile.
pub(crate) fn pile_len(piles: &[PileSnapshot], pile: PileRef) -> usize {
    piles
        .iter()
        .find(|p| p.pile == pile)
        .map_or(0, |p| p.cards.len())
}

/// The piles of a deal, in exactly this order.
#[track_caller]
pub(crate) fn assert_pile_order(piles: &[PileSnapshot], expected: &[PileRef]) {
    let order: Vec<PileRef> = piles.iter().map(|p| p.pile).collect();
    assert_eq!(order, expected);
}

/// A dealt column: no card face down, except that it has exactly one face-up card, on top.
#[track_caller]
pub(crate) fn assert_one_face_up_on_top(cards: &[TableCard]) {
    let face_up: Vec<bool> = cards.iter().map(|c| c.face_up).collect();
    assert_eq!(face_up.iter().filter(|up| **up).count(), 1);
    assert_eq!(face_up.last(), Some(&true));
}

/// Every card in `cards` is face down, as the stock is when dealt.
#[track_caller]
pub(crate) fn assert_all_face_down(cards: &[TableCard]) {
    assert!(cards.iter().all(|c| !c.face_up));
}

/// Every card of a `deck_size`-card deal is on the table exactly once, with ids `0..deck_size`.
#[track_caller]
pub(crate) fn assert_deck_dealt_once(piles: &[PileSnapshot], deck_size: u16) {
    let mut ids: Vec<u16> = piles
        .iter()
        .flat_map(|pile| pile.cards.iter().map(|c| c.card.id.0))
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, (0..deck_size).collect::<Vec<u16>>());
}

/// Dealing `seed` twice with `deal` gives the same piles.
#[track_caller]
pub(crate) fn assert_same_seed_same_deal(seed: u64, deal: impl Fn(u64) -> Vec<PileSnapshot>) {
    assert_eq!(deal(seed), deal(seed), "seed {seed}");
}
