//! The steps of a Klondike position: every direct move, the talon plays that need stock draws first,
//! and the pruned, ordered list the search walks.

mod pack;
mod score;

use super::position::{Position, TALON_CAPACITY};
pub(in crate::solver_models) use crate::solver_models::board::Dest;
use crate::solver_models::board::{TableStep, Talon, collect_direct, collect_placements};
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

impl Step {
    #[inline]
    fn from_table(step: TableStep) -> Self {
        match step {
            TableStep::Stack { from, to, count } => Self::Run { from, to, count },
            TableStep::Up { from } => Self::Up { from },
            TableStep::Talon { draws, to } => Self::Talon { draws, to },
            TableStep::Down { suit, to } => Self::Down { suit, to },
        }
    }

    #[inline]
    fn into_table(self) -> TableStep {
        match self {
            Self::Run { from, to, count } => TableStep::Stack { from, to, count },
            Self::Up { from } => TableStep::Up { from },
            Self::Talon { draws, to } => TableStep::Talon { draws, to },
            Self::Down { suit, to } => TableStep::Down { suit, to },
        }
    }
}

impl Position {
    /// Every legal move except the stock draws, each once (onto an empty column, only the first).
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
