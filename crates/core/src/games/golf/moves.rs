//! Move generation and the hint of Golf.

use super::{COLUMNS, Golf, index_ref};
use crate::moves::Move;
use crate::pile::PileRef;

pub(super) fn columns() -> impl Iterator<Item = PileRef> {
    (0..COLUMNS).map(|i| PileRef::Tableau(index_ref(i)))
}

pub(super) fn play(from: PileRef) -> Move {
    Move::Transfer {
        from,
        to: PileRef::Waste,
        count: 1,
    }
}

impl Golf {
    /// Every move [`Golf::execute`] accepts: the stock turn, then each column whose top card
    /// goes onto the waste.
    pub(super) fn enumerate_moves(&self) -> Vec<Move> {
        let stock = (!self.stock.is_empty()).then_some(Move::Stock);
        let plays = columns().filter(|&from| self.can_play(from)).map(play);
        stock.into_iter().chain(plays).collect()
    }

    /// The hint candidates: the play from the column with the most cards left first (the lowest
    /// column on a tie), because a tall column is the hardest to clear; the stock turn last.
    pub(super) fn suggestions(&self) -> Vec<Move> {
        let mut plays: Vec<(std::cmp::Reverse<usize>, Move)> = columns()
            .filter(|&from| self.can_play(from))
            .map(|from| {
                let height = self.column(from).map_or(0, Vec::len);
                (std::cmp::Reverse(height), play(from))
            })
            .collect();
        plays.sort_by_key(|&(height, _)| height);
        let mut ranked: Vec<Move> = plays.into_iter().map(|(_, mv)| mv).collect();
        if !self.stock.is_empty() {
            ranked.push(Move::Stock);
        }
        ranked
    }
}
