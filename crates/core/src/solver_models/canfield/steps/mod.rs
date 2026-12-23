//! The steps of a Canfield position: every direct move, the talon plays that need stock draws
//! first, and the ordered list the search walks.

mod pack;
mod score;

use super::position::{COLUMNS, Position};
use crate::solver_models::board::{Dest, for_accepted_columns};
use crate::solver_models::face::Face;
use crate::solver_models::search::StepBuf;

/// More stock moves than a pass to its end, the turn of the waste and a whole pass can need.
pub(super) const MAX_DRAWS: u8 = 72;

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Step {
    /// The top `count` cards of a column onto another column.
    Run { from: u8, to: u8, count: u8 },
    /// The top card of a column onto its foundation.
    Up { from: u8 },
    /// The top card of the reserve.
    Reserve { to: Dest },
    /// `draws` stock moves, then the waste top to `to`. `draws` is 0 for the current waste top.
    Talon { draws: u8, to: Dest },
}

fn index(value: usize) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

impl Position {
    /// Every legal move except the stock draws, each once (onto an empty column, only the first).
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        for from in 0..COLUMNS {
            self.column_moves(from, out);
        }
        if let Some(card) = self.reserve_top() {
            self.placements(card, |to| Step::Reserve { to }, out);
        }
        if let Some(card) = self.talon.waste_top() {
            self.placements(card, |to| Step::Talon { draws: 0, to }, out);
        }
    }

    fn column_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        let cards = self.columns.cards(from);
        let Some(&top) = cards.last() else {
            return;
        };
        if self.foundations.accepts(top) {
            out.push(Step::Up { from: index(from) });
        }
        let longest_part = if self.partial_move { cards.len() } else { 1 };
        for (start, &head) in cards.iter().enumerate().take(longest_part) {
            for_accepted_columns(
                &self.columns,
                |to| to != from && self.accepts(to, head),
                |to| {
                    out.push(Step::Run {
                        from: index(from),
                        to,
                        count: index(cards.len() - start),
                    });
                },
            );
        }
    }

    fn placements(&self, card: Face, step: impl Fn(Dest) -> Step, out: &mut StepBuf<Step>) {
        if self.foundations.accepts(card) {
            out.push(step(Dest::Foundation));
        }
        for_accepted_columns(
            &self.columns,
            |to| self.accepts(to, card),
            |to| out.push(step(Dest::Column(to))),
        );
    }

    /// The plays of every card the stock can bring to the top of the waste, with the number of
    /// stock moves each needs. A length of the waste that comes back ends the round.
    fn talon_plays(&self, out: &mut StepBuf<Step>) {
        let mut talon = self.talon.clone();
        let mut seen = 1_u64 << talon.waste().len();
        for draws in 1..=MAX_DRAWS {
            if !talon.draw_redeal(self.draw) {
                return;
            }
            let length = 1_u64 << talon.waste().len();
            if seen & length != 0 {
                return;
            }
            seen |= length;
            if let Some(card) = talon.waste_top() {
                self.placements(card, |to| Step::Talon { draws, to }, out);
            }
        }
    }

    /// The steps worth searching, best first. Only the move of a whole column onto an empty one is
    /// left out: it changes nothing but the order of the columns.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        self.direct(out);
        self.talon_plays(out);
        out.score_and_sort_desc(|step| self.score_step(step));
    }
}
