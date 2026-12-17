//! Playing and settling FreeCell moves on [`Position`].

use super::is_safe_for;
use super::position::Position;
use super::steps::Step;
#[cfg(test)]
use crate::moves::Move;
use crate::solver::board::{cell, play_up, settle_with_cells, tableau, transfer};
use crate::solver::face::NONE;
use crate::solver::search::MoveSink;

impl Position {
    pub(super) fn settle_with(&mut self, sink: &mut impl MoveSink) {
        let rules = self.rules;
        settle_with_cells(
            &mut self.foundations,
            &mut self.columns,
            self.column_count,
            &mut self.cells[..self.cell_count],
            |home, card| is_safe_for(rules, home, card),
            sink,
        );
    }

    fn play_to_cell(&mut self, from: usize, sink: &mut impl MoveSink) {
        if let Some(free) = self.first_free_cell()
            && let Some(card) = self.columns.top(from)
        {
            sink.emit(|| transfer(tableau(from), cell(free), 1));
            self.columns.pop(from);
            self.cells[free] = card;
        }
    }

    fn play_from_cell(&mut self, index: usize, to: usize, sink: &mut impl MoveSink) {
        sink.emit(|| transfer(cell(index), tableau(to), 1));
        self.columns.push(to, self.cells[index]);
        self.cells[index] = NONE;
    }

    fn play_up_cell(&mut self, index: usize, sink: &mut impl MoveSink) {
        let card = self.cells[index];
        sink.emit(|| transfer(cell(index), self.foundations.pile_for(card), 1));
        self.cells[index] = NONE;
        self.foundations.place(card);
    }

    fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Run { from, to, count } => {
                let (from, to) = (usize::from(from), usize::from(to));
                sink.emit(|| transfer(tableau(from), tableau(to), count));
                self.columns.move_top(from, to, count);
            }
            Step::ToCell { from } => self.play_to_cell(usize::from(from), sink),
            Step::FromCell { cell: index, to } => {
                self.play_from_cell(usize::from(index), usize::from(to), sink);
            }
            Step::Up { from } => {
                play_up(
                    &mut self.columns,
                    &mut self.foundations,
                    usize::from(from),
                    sink,
                );
            }
            Step::UpCell { cell: index } => self.play_up_cell(usize::from(index), sink),
        }
    }

    pub(super) fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        self.play(step, sink);
        self.settle_with(sink);
    }

    /// The engine move of a step, for the tests.
    #[cfg(test)]
    pub(super) fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        self.clone().play(step, &mut moves);
        moves.pop()
    }
}
