//! The steps of a Yukon position: every group move, the plays of the talon after the stock draws
//! they need (Australian Patience), the moves back from a foundation, and the ordered list the
//! search walks. Nothing that can matter is left out, so an exhausted search is a proof.

mod pack;
mod score;

use super::play::is_safe;
use super::position::Position;
use crate::rules::BuildRule;
pub(in crate::solver_models) use crate::solver_models::board::Dest;
use crate::solver_models::board::{Foundations, TableStep, collect_direct, collect_placements};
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

impl Step {
    #[inline]
    fn from_table(step: TableStep) -> Self {
        match step {
            TableStep::Stack { from, to, count } => Self::Group { from, to, count },
            TableStep::Up { from } => Self::Up { from },
            TableStep::Talon { draws, to } => Self::Talon { draws, to },
            TableStep::Down { suit, to } => Self::Down { suit, to },
        }
    }

    #[inline]
    fn into_table(self) -> TableStep {
        match self {
            Self::Group { from, to, count } => TableStep::Stack { from, to, count },
            Self::Up { from } => TableStep::Up { from },
            Self::Talon { draws, to } => TableStep::Talon { draws, to },
            Self::Down { suit, to } => TableStep::Down { suit, to },
        }
    }
}

impl Position {
    /// Every legal move except the stock draws, each once (onto an empty column, only the first).
    #[cfg(test)]
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        collect_direct(
            &self.columns,
            &self.foundations,
            &self.talon,
            |_, _| true,
            |to, card| self.accepts(to, card),
            Step::from_table,
            out,
        );
    }

    /// Foundation retreats worth searching: none in `DownSameSuit` (a card could only host the
    /// lower card of its suit, already home), and never for a card safe at home in other rules.
    fn allows_retreat(&self, home: &Foundations, card: Face) -> bool {
        !matches!(self.build(), BuildRule::DownSameSuit) && !is_safe(self.build(), home, card)
    }

    /// The plays of every card the stock can still bring to the top of the waste. Drawing without
    /// playing is never a step of its own: it can always be postponed until the play it prepares.
    fn talon_plays(&self, out: &mut StepBuf<Step>) {
        let drawn = (1..).map_while(|draws| Some((draws, self.talon.drawn_by(draws)?)));
        for (draws, card) in drawn {
            collect_placements(
                &self.columns,
                &self.foundations,
                card,
                draws,
                |to, c| self.accepts(to, c),
                Step::from_table,
                out,
            );
        }
    }

    /// The steps worth searching, best first. Only moves that cannot matter are left out: a whole
    /// column without face-down cards to an empty column only swaps two columns, and a card that
    /// is safe at home never needs to return from its foundation.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        collect_direct(
            &self.columns,
            &self.foundations,
            &self.talon,
            |home, card| self.allows_retreat(home, card),
            |to, card| self.accepts(to, card),
            Step::from_table,
            out,
        );
        self.talon_plays(out);
        out.score_and_sort_desc(|step| self.score_step(step));
    }
}
