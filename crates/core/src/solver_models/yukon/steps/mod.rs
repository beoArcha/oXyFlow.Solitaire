//! The steps of a Yukon position: every group move, the plays of the talon after the stock draws
//! they need (Australian Patience), the moves back from a foundation, and the ordered list the
//! search walks. Nothing that can matter is left out, so an exhausted search is a proof.

mod pack;
mod score;

use super::play::is_safe;
use super::position::{COLUMNS, Position};
use crate::rules::BuildRule;
pub(in crate::solver_models) use crate::solver_models::board::Dest;
use crate::solver_models::board::{SUITS, for_accepted_columns};
use crate::solver_models::face::Face;
use crate::solver_models::search::StepBuf;

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Step {
    /// The top `count` cards of a column, in any order, onto another column.
    Group { from: u8, to: u8, count: u8 },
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
    #[cfg(test)]
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        for from in 0..COLUMNS {
            self.column_moves(from, out);
        }
        if let Some(card) = self.talon.waste_top() {
            self.placements(card, 0, out);
        }
        for suit in 0..index(SUITS) {
            self.retreats(suit, out);
        }
    }

    fn column_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        if self
            .columns
            .top(from)
            .is_some_and(|top| self.foundations.accepts(top))
        {
            out.push(Step::Up { from: index(from) });
        }
        for (count, &card) in (1..).zip(self.columns.face_up(from).iter().rev()) {
            self.push_groups(from, card, count, out);
        }
    }

    fn push_groups(&self, from: usize, card: Face, count: u8, out: &mut StepBuf<Step>) {
        for_accepted_columns(
            &self.columns,
            |to| to != from && self.accepts(to, card),
            |to| {
                out.push(Step::Group {
                    from: index(from),
                    to,
                    count,
                });
            },
        );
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
                });
            },
        );
    }

    #[cfg(test)]
    fn retreats(&self, suit: u8, out: &mut StepBuf<Step>) {
        let Some(card) = self.foundations.top(suit) else {
            return;
        };
        self.retreats_for(suit, card, out);
    }

    fn retreats_for(&self, suit: u8, card: Face, out: &mut StepBuf<Step>) {
        for_accepted_columns(
            &self.columns,
            |to| self.accepts(to, card),
            |to| out.push(Step::Down { suit, to }),
        );
    }

    /// Foundation retreats worth searching: none in `DownSameSuit` (a card could only host the
    /// lower card of its suit, already home), and never for a card safe at home in other rules.
    fn useful_retreats(&self, out: &mut StepBuf<Step>) {
        if matches!(self.build(), BuildRule::DownSameSuit) {
            return;
        }
        for suit in 0..index(SUITS) {
            let Some(card) = self.foundations.top(suit) else {
                continue;
            };
            if !is_safe(self.build(), &self.foundations, card) {
                self.retreats_for(suit, card, out);
            }
        }
    }

    /// The plays of every card the stock can still bring to the top of the waste. Drawing without
    /// playing is never a step of its own: it can always be postponed until the play it prepares.
    fn talon_plays(&self, out: &mut StepBuf<Step>) {
        let drawn = (1..).map_while(|draws| Some((draws, self.talon.drawn_by(draws)?)));
        for (draws, card) in drawn {
            self.placements(card, draws, out);
        }
    }

    /// The steps worth searching, best first. Only moves that cannot matter are left out: a whole
    /// column without face-down cards to an empty column only swaps two columns, and a card that
    /// is safe at home never needs to return from its foundation.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        for from in 0..COLUMNS {
            self.column_moves(from, out);
        }
        if let Some(card) = self.talon.waste_top() {
            self.placements(card, 0, out);
        }
        self.useful_retreats(out);
        self.talon_plays(out);
        out.score_and_sort_desc(|step| self.score_step(step));
    }
}
