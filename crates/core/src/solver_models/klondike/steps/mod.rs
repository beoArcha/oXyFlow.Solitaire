//! The steps of a Klondike position: every direct move, the talon plays that need stock draws first,
//! and the pruned, ordered list the search walks.

mod pack;
mod score;

use super::position::{COLUMNS, Position, SUITS, TALON_CAPACITY};
pub(in crate::solver_models) use crate::solver_models::board::Dest;
use crate::solver_models::board::{Talon, for_accepted_columns};
use crate::solver_models::face::Face;
use crate::solver_models::search::StepBuf;

/// More stock moves than a full pass through the talon can need.
const MAX_DRAWS: u8 = 64;

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Step {
    /// The top `count` cards of a column onto another column.
    Run { from: u8, to: u8, count: u8 },
    /// The top card of a column onto its foundation.
    Up { from: u8 },
    /// `draws` stock moves, then the waste top to `to`. `draws` is 0 for the current waste top.
    Talon { draws: u8, to: Dest },
    /// The top card of the foundation of `suit` back onto a column.
    Down { suit: u8, to: u8 },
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
        if let Some(card) = self.talon.waste_top() {
            self.placements(card, 0, out);
        }
        for suit in 0..SUITS {
            self.retreats(suit, out);
        }
    }

    fn column_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        let up = self.columns.face_up(from);
        if self
            .columns
            .top(from)
            .is_some_and(|top| self.foundations.accepts(top))
        {
            out.push(Step::Up { from: index(from) });
        }
        for count in 1..=up.len() {
            self.push_runs(from, up[up.len() - count], count, out);
        }
    }

    fn push_runs(&self, from: usize, card: Face, count: usize, out: &mut StepBuf<Step>) {
        let mut empty_done = false;
        for to in (0..COLUMNS).filter(|&to| to != from) {
            let empty = self.columns.is_empty(to);
            if self.accepts(to, card) && !(empty && empty_done) {
                empty_done |= empty;
                out.push(Step::Run {
                    from: index(from),
                    to: index(to),
                    count: index(count),
                });
            }
        }
    }

    /// The plays of `card`, the waste top after `draws` stock moves.
    fn placements(&self, card: Face, draws: u8, out: &mut StepBuf<Step>) {
        if self.foundations.accepts(card) {
            out.push(Step::Talon {
                draws,
                to: Dest::Foundation,
            });
        }
        for_accepted_columns(
            &self.columns,
            |to| self.accepts(to, card),
            |to| {
                out.push(Step::Talon {
                    draws,
                    to: Dest::Column(to),
                })
            },
        );
    }

    fn retreats(&self, suit: usize, out: &mut StepBuf<Step>) {
        let Some(card) = self.foundations.top(index(suit)) else {
            return;
        };
        for_accepted_columns(
            &self.columns,
            |to| self.accepts(to, card),
            |to| {
                out.push(Step::Down {
                    suit: index(suit),
                    to,
                })
            },
        );
    }

    /// The plays of every card the stock can bring to the top of the waste, with the number of
    /// stock moves each needs.
    fn talon_plays(&self, out: &mut StepBuf<Step>) {
        let mut seen = waste_bit(&self.talon);
        let mut talon = self.talon.clone();
        for draws in 1..=MAX_DRAWS {
            if talon.is_empty() || !talon.draw_redeal(self.draw) {
                return;
            }
            let bit = waste_bit(&talon);
            if seen & bit != 0 {
                return;
            }
            seen |= bit;
            if let Some(card) = talon.waste_top() {
                self.placements(card, draws, out);
            }
        }
    }

    /// The steps worth searching, best first: only moves that cannot matter are left out.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        self.direct(out);
        self.talon_plays(out);
        out.score_and_sort_desc(|step| self.score_step(step));
    }
}

fn waste_bit(talon: &Talon<TALON_CAPACITY>) -> u32 {
    u32::try_from(talon.in_order().1)
        .ok()
        .and_then(|len| 1_u32.checked_shl(len))
        .unwrap_or(0)
}
