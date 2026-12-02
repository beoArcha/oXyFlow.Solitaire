//! Helpers for the core unit tests: cards written as text, and the move canonicalization the
//! solver tests compare their model against.

use crate::card::{Card, CardId, Rank, Suit};
use crate::games::index_ref;
use crate::moves::Move;
use crate::pile::PileRef;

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
