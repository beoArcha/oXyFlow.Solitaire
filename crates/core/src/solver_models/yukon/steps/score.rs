use super::super::position::Position;
use super::Step;
use crate::solver_models::board::{
    EXPOSING_ACCEPTED_SCORE, RETREAT_SCORE, score_talon, score_up, score_whole_stack,
};
use crate::solver_models::face::Face;

/// Growing penalty for each stock draw a talon play needs first.
const PER_TALON_DRAW: u32 = 20;
/// Score of a whole-group move onto an occupied column that reveals nothing.
const WHOLE_GROUP_SCORE: u32 = 450;
/// Score of a partial group move onto an empty column.
const PARTIAL_TO_EMPTY_SCORE: u32 = 400;
/// Score of a partial group move that leaves a card it still fits on.
const CONTINUING_RUN_SCORE: u32 = 100;
/// Score of any other partial group move.
const PLAIN_PARTIAL_SCORE: u32 = 300;

impl Position {
    pub(super) fn score_step(&self, step: Step) -> Option<u32> {
        match step {
            Step::Group { from, to, count } => {
                self.score_group(usize::from(from), usize::from(to), usize::from(count))
            }
            Step::Up { from } => Some(score_up(&self.columns, usize::from(from))),
            Step::Talon { draws, to } => {
                Some(score_talon(&self.columns, draws, to, PER_TALON_DRAW))
            }
            Step::Down { .. } => Some(RETREAT_SCORE),
        }
    }

    fn score_group(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let (up, hidden) = (self.columns.face_up(from), self.columns.hidden(from));
        let to_empty = self.columns.is_empty(to);
        let (rest, group) = up.split_at_checked(up.len().checked_sub(count)?)?;
        match rest.last() {
            None => score_whole_stack(hidden, to_empty, WHOLE_GROUP_SCORE),
            Some(&exposed) => Some(self.score_partial_group(exposed, *group.first()?, to_empty)),
        }
    }

    fn score_partial_group(&self, exposed: Face, moving: Face, to_empty: bool) -> u32 {
        if self.foundations.accepts(exposed) {
            return EXPOSING_ACCEPTED_SCORE;
        }
        if self.fits(exposed, moving) {
            return CONTINUING_RUN_SCORE;
        }
        if to_empty {
            PARTIAL_TO_EMPTY_SCORE
        } else {
            PLAIN_PARTIAL_SCORE
        }
    }
}
