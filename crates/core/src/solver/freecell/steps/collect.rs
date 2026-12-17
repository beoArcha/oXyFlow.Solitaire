//! Move generation for FreeCell columns.

use super::super::position::Position;
use super::{Step, index};
use crate::rules::RunTarget;
use crate::solver::search::StepBuf;

impl Position {
    pub(super) fn column_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        let Some(top) = self.top(from) else {
            return;
        };
        if self.foundations.accepts(top) {
            out.push(Step::Up { from: index(from) });
        }
        if self.free_cells() > 0 {
            out.push(Step::ToCell { from: index(from) });
        }
        self.occupied_column_moves(from, out);
        if let Some(empty) = self.first_empty_column() {
            self.empty_column_moves(from, empty, out);
        }
    }

    fn occupied_column_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        let cards = self.columns.cards(from);
        let max_count = self.run_len(from).min(self.capacity(RunTarget::Occupied));
        for to in (0..self.column_count).filter(|&to| to != from) {
            let Some(target) = self.top(to) else {
                continue;
            };
            let count =
                (1..=max_count).find(|&count| self.fits(target, cards[cards.len() - count]));
            if let Some(count) = count {
                out.push(Step::Run {
                    from: index(from),
                    to: index(to),
                    count: index(count),
                });
            }
        }
    }

    fn empty_column_moves(&self, from: usize, empty: usize, out: &mut StepBuf<Step>) {
        let cards = self.columns.cards(from);
        let max_count = self.run_len(from).min(self.capacity(RunTarget::Empty));
        for count in 1..=max_count {
            let bottom = cards[cards.len() - count];
            if self.accepts(empty, bottom) {
                out.push(Step::Run {
                    from: index(from),
                    to: index(empty),
                    count: index(count),
                });
            }
        }
    }
}
