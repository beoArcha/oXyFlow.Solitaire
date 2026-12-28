//! Move generation, rule-based hints and forced finish of Monte Carlo.

use super::{GRID_SIZE, MonteCarlo};
use crate::games::finish::{NODE_BUDGET, bounded_finish_dfs};
use crate::games::index_ref;
use crate::moves::Move;
use crate::pile::PileRef;

impl MonteCarlo {
    /// Every move [`MonteCarlo::execute`] accepts: matching adjacent pairs (each listed once with
    /// `first < second`), any single-card removals allowed by the pair rule, and [`Move::Stock`]
    /// when closing gaps or refilling from the stock would change the grid.
    pub(super) fn enumerate_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        for index in 0..GRID_SIZE {
            if let Some(card) = self.grid.get(index)
                && self.pair_rule.removes_alone(card)
            {
                moves.push(Move::Remove {
                    first: PileRef::Tableau(index_ref(index)),
                    second: None,
                });
            }
        }
        for (first, card_a, second, card_b) in self.grid.adjacent_pairs() {
            if self.pair_rule.matches(card_a, card_b) {
                moves.push(Move::Remove {
                    first: PileRef::Tableau(index_ref(first)),
                    second: Some(PileRef::Tableau(index_ref(second))),
                });
            }
        }
        if self.can_consolidate() {
            moves.push(Move::Stock);
        }
        moves
    }

    /// Ranked hint candidates: removable pairs in reading order, then closing gaps when no pair
    /// is preferred.
    pub(super) fn suggestions(&self) -> Vec<Move> {
        self.enumerate_moves()
    }

    /// Once the stock is empty every remaining card is visible on the grid, so a bounded DFS
    /// verifies whether the rest of the board clears to a certain win.
    pub(super) fn finishing_moves(&self) -> Option<Vec<Move>> {
        if !self.stock.is_empty() {
            return None;
        }
        bounded_finish_dfs(self, NODE_BUDGET, Self::enumerate_moves)
    }
}
