//! Move generation, rule-based hints and forced finish of Nestor.

use std::cmp::Reverse;

use super::{COLUMNS, FREE_CARDS, Nestor};
use crate::card::Card;
use crate::games::finish::greedy_finish;
use crate::games::index_ref;
use crate::games::parts::PairRule;
use crate::moves::Move;
use crate::pile::PileRef;

impl Nestor {
    fn available_cards(&self) -> Vec<(PileRef, Card)> {
        let mut available = Vec::with_capacity(COLUMNS + FREE_CARDS);
        for (index, column) in self.columns.iter().enumerate() {
            if let Some(&card) = column.last() {
                available.push((PileRef::Tableau(index_ref(index)), card));
            }
        }
        let active = self.active_reserve();
        for (index, slot) in self.free.iter().enumerate() {
            if (!self.reserve_row || active == Some(index))
                && let Some(card) = *slot
            {
                available.push((PileRef::Cell(index_ref(index)), card));
            }
        }
        available
    }

    /// Every removable same-rank pair listed once in a fixed order: column tops `0..8`, then free
    /// cards `0..4`, yielding column-column, column-free and free-free pairs.
    pub(super) fn enumerate_moves(&self) -> Vec<Move> {
        let available = self.available_cards();
        let mut moves = Vec::new();
        for (i, &(first, card_a)) in available.iter().enumerate() {
            for &(second, card_b) in &available[i + 1..] {
                if PairRule::SameRank.matches(card_a, card_b) {
                    moves.push(Move::Remove {
                        first,
                        second: Some(second),
                    });
                }
            }
        }
        moves
    }

    fn pile_height(&self, pile: PileRef) -> usize {
        match pile {
            PileRef::Tableau(i) => self.columns[usize::from(i)].len(),
            PileRef::Cell(_)
            | PileRef::Foundation(_)
            | PileRef::Stock
            | PileRef::Waste
            | PileRef::Pyramid { .. } => 0,
        }
    }

    /// Ranked hint candidates: legal pairs sorted stably by combined height of their columns so
    /// pairs uncovering buried cards come before pairs spending free cards; ties keep the order of
    /// [`Nestor::enumerate_moves`].
    pub(super) fn suggestions(&self) -> Vec<Move> {
        let mut moves = self.enumerate_moves();
        moves.sort_by_key(|mv| {
            let depth = match mv {
                Move::Remove {
                    first,
                    second: Some(second),
                } => self.pile_height(*first) + self.pile_height(*second),
                Move::Remove { second: None, .. }
                | Move::Stock
                | Move::Transfer { .. }
                | Move::Redeal
                | Move::Extract { .. } => 0,
            };
            Reverse(depth)
        });
        moves
    }

    /// Once every column holds at most one card, every remaining card is available and every rank
    /// appears an even number of times, so any greedy sequence of pair removals finishes the game.
    pub(super) fn finishing_moves(&self) -> Option<Vec<Move>> {
        if self.columns.iter().any(|column| column.len() > 1) {
            return None;
        }
        greedy_finish(self, |game| game.enumerate_moves().into_iter().next())
    }
}
