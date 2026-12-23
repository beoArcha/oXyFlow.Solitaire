//! Building positions from text for the solver tests. Cards are written as `"AS"`, `"10H"`, `"KD"`.

use crate::games::snapshot;
use crate::pile::{PileRef, PileSnapshot};
use crate::test_support::cards;

const RANKS: [&str; 13] = [
    "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
];

/// A pile of the face-down cards `down` below the face-up cards `up`, both bottom to top.
pub(in crate::solver_models) fn pile(pile: PileRef, down: &str, up: &str) -> PileSnapshot {
    snapshot(pile, &cards(down), &cards(up))
}

/// The cards of `suit` from `from` up to the king, ace low, as text: `run_of('S', 3)` is
/// `"3S 4S ... KS"`.
pub(in crate::solver_models) fn run_of(suit: char, from: usize) -> String {
    RANKS[from - 1..]
        .iter()
        .map(|rank| format!("{rank}{suit}"))
        .collect::<Vec<_>>()
        .join(" ")
}
