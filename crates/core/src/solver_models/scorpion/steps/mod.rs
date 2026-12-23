//! Complete step generation for the Scorpion family: every column group move, every reserve play
//! (Three Blind Mice) and the one-time stock deal (Scorpion and Wasp), ordered best first.

mod pack;
mod score;

use super::play::is_complete_run;
use super::position::Position;
use crate::rules::BuildRule;
use crate::solver_models::face::{self, Face, KING, NONE, rank};
use crate::solver_models::search::StepBuf;

/// One edge of the Scorpion-family search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Step {
    /// Deals the remaining stock cards face up onto the first columns.
    Deal,
    /// Moves the single card of reserve `cell` onto column `to`.
    Reserve { cell: u8, to: u8 },
    /// Moves the top `count` face-up cards of column `from` onto column `to`.
    Group { from: u8, to: u8, count: u8 },
}

fn index(value: usize) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

impl Position {
    /// Complete ordered step list. Only pure symmetry no-ops are left out:
    /// - duplicate empty columns beyond the stock targets,
    /// - moving a whole face-up column between two symmetric columns, and
    /// - splitting a same-suit descending pair into an empty column once the stock is empty.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        for from in 0..self.active_columns {
            self.column_moves(from, out);
        }
        for slot in 0..self.reserve_count {
            self.reserve_moves(slot, out);
        }
        if self.stock_len > 0 {
            out.push(Step::Deal);
        }
        out.score_and_sort_desc(|step| Some(self.score_step(step)));
    }

    fn column_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        let up = self.columns.face_up(from);
        for (at, &card) in up.iter().enumerate() {
            let count = index(up.len() - at);
            if let Some(to) = self.build_target(Some(from), card) {
                out.push(Step::Group {
                    from: index(from),
                    to,
                    count,
                });
            }
            if self.empty_accepts(card) {
                self.push_empty_group_moves(from, at, count, out);
            }
        }
    }

    fn push_empty_group_moves(&self, from: usize, at: usize, count: u8, out: &mut StepBuf<Step>) {
        if self.splits_descending_without_stock(from, at) {
            return;
        }
        let pure_swap = at == 0
            && self.columns.hidden(from) == 0
            && !is_complete_run(self.columns.face_up(from));
        let fixed = self.fixed_columns();
        self.for_empty_targets(|to| {
            let symmetric_swap = pure_swap && from >= fixed && usize::from(to) >= fixed;
            if !symmetric_swap {
                out.push(Step::Group {
                    from: index(from),
                    to,
                    count,
                });
            }
        });
    }

    fn splits_descending_without_stock(&self, from: usize, at: usize) -> bool {
        let up = self.columns.face_up(from);
        self.stock_len == 0
            && at
                .checked_sub(1)
                .is_some_and(|prev| face::fits(BuildRule::DownSameSuit, up[prev], up[at]))
    }

    fn reserve_moves(&self, slot: usize, out: &mut StepBuf<Step>) {
        let card = self.reserves[slot];
        if card == NONE {
            return;
        }
        let cell = index(slot);
        if let Some(to) = self.build_target(None, card) {
            out.push(Step::Reserve { cell, to });
        }
        if self.empty_accepts(card) {
            self.for_empty_targets(|to| out.push(Step::Reserve { cell, to }));
        }
    }

    /// Unique non-empty column whose top card is `card`'s same-suit parent, if any.
    fn build_target(&self, from: Option<usize>, card: Face) -> Option<u8> {
        if rank(card) == KING {
            return None;
        }
        let parent = card + 1;
        (0..self.active_columns)
            .find(|&to| Some(to) != from && self.columns.top(to) == Some(parent))
            .map(index)
    }

    /// Visits every distinct empty target column: each empty column among the stock targets, plus
    /// at most the first empty column among the symmetric remaining columns.
    fn for_empty_targets(&self, mut visit: impl FnMut(u8)) {
        let fixed = self.fixed_columns();
        for to in 0..fixed {
            if self.columns.is_empty(to) {
                visit(index(to));
            }
        }
        if let Some(to) = (fixed..self.active_columns).find(|&col| self.columns.is_empty(col)) {
            visit(index(to));
        }
    }
}
