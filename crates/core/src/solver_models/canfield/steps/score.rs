//! The order of the steps: what is worth trying first.

use super::Step;
use crate::solver_models::board::Dest;
use crate::solver_models::canfield::position::Position;

/// Score of a card going to its foundation.
const HOME_SCORE: u32 = 900;
/// Score of a reserve card onto a column.
const RESERVE_SCORE: u32 = 800;
/// Score of a whole column onto another one while the reserve fills the gap.
const REFILLED_RUN_SCORE: u32 = 700;
/// Score of a whole column onto another one that leaves a column empty.
const EMPTYING_RUN_SCORE: u32 = 500;
/// Score of a talon card onto a column.
const TALON_SCORE: u32 = 400;
/// Score of a part of a column onto another one.
const PARTIAL_RUN_SCORE: u32 = 200;

impl Position {
    pub(super) fn score_step(&self, step: Step) -> Option<u32> {
        match step {
            Step::Run { from, to, count } => {
                let whole = usize::from(count) == self.columns.len(usize::from(from));
                self.score_run(whole, self.columns.is_empty(usize::from(to)))
            }
            Step::Up { .. } => Some(HOME_SCORE),
            Step::Reserve { to } => Some(score_place(to, RESERVE_SCORE)),
            Step::Talon { draws, to } => {
                Some(score_place(to, TALON_SCORE).saturating_sub(u32::from(draws)))
            }
        }
    }

    fn score_run(&self, whole: bool, to_empty: bool) -> Option<u32> {
        match (whole, to_empty) {
            (true, true) => None,
            (true, false) if self.reserve_len > 0 => Some(REFILLED_RUN_SCORE),
            (true, false) => Some(EMPTYING_RUN_SCORE),
            (false, _) => Some(PARTIAL_RUN_SCORE),
        }
    }
}

fn score_place(to: Dest, onto_column: u32) -> u32 {
    match to {
        Dest::Foundation => HOME_SCORE,
        Dest::Column(_) => onto_column,
    }
}
