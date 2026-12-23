//! Sound dead-position check for `EmptyColumn::KingOnly` Scorpion variants (Scorpion and Three
//! Blind Mice).
//!
//! When only kings may enter an empty column, a non-king card at the base of a column that still
//! hides face-down cards (`up[0]` when `hidden > 0`) has no face-up card beneath it and cannot
//! start a complete king-to-ace run in place, so it can only leave its column by moving onto its
//! same-suit parent (`card + 1`). Whenever it leaves, the next face-down card flips up into
//! `up[0]` with the remaining face-down cards still beneath it. A monotone fixed point over
//! reachable face-up cards therefore proves a position unwinnable whenever any face-down card can
//! never become reachable.

use super::position::Position;
use crate::rules::EmptyColumn;
use crate::solver_models::board::FULL_DECK_BITS;
use crate::solver_models::face::{Face, KING, rank};

#[inline]
fn bit_of(card: Face) -> u64 {
    1_u64 << card
}

#[inline]
fn can_leave(card: Face, reachable: u64) -> bool {
    rank(card) == KING || reachable & bit_of(card + 1) != 0
}

impl Position {
    /// True when a sound face-down dependency cycle proves no win is reachable.
    pub(super) fn is_dead(&self) -> bool {
        if !matches!(self.empty_column(), EmptyColumn::KingOnly) || self.columns.total_hidden() == 0
        {
            return false;
        }
        let mut hidden_mask = 0_u64;
        for column in 0..self.active_columns {
            let hidden = usize::from(self.columns.hidden(column));
            if hidden > 0 && self.columns.face_up(column).is_empty() {
                return false;
            }
            for &card in &self.columns.cards(column)[..hidden] {
                hidden_mask |= bit_of(card);
            }
        }
        let mut reachable = FULL_DECK_BITS & !hidden_mask;
        while self.advance_reachable(&mut reachable) {}
        hidden_mask & !reachable != 0
    }

    fn advance_reachable(&self, reachable: &mut u64) -> bool {
        let before = *reachable;
        for column in 0..self.active_columns {
            self.propagate_column(column, reachable);
        }
        *reachable != before
    }

    fn propagate_column(&self, column: usize, reachable: &mut u64) {
        let hidden = usize::from(self.columns.hidden(column));
        if hidden == 0 {
            return;
        }
        let cards = self.columns.cards(column);
        let Some(&base) = cards.get(hidden) else {
            return;
        };
        if !can_leave(base, *reachable) {
            return;
        }
        for idx in (0..hidden).rev() {
            let uncovered = cards[idx];
            *reachable |= bit_of(uncovered);
            if !can_leave(uncovered, *reachable) {
                break;
            }
        }
    }
}
