use super::super::is_safe;
use super::super::position::Position;
use super::Step;
use crate::solver_models::board::{
    EXPOSING_ACCEPTED_SCORE, RETREAT_SCORE, score_talon, score_up, score_whole_stack,
};

/// Penalty for each stock draw a talon play needs first.
const PER_TALON_DRAW: u32 = 1;
/// Score of a whole-column move that reveals nothing.
const WHOLE_RUN_SCORE: u32 = 400;
/// Score of any other partial run move.
const PLAIN_RUN_SCORE: u32 = 150;

impl Position {
    pub(super) fn score_step(&self, step: Step) -> Option<u32> {
        match step {
            Step::Run { from, to, count } => {
                self.score_run(usize::from(from), usize::from(to), usize::from(count))
            }
            Step::Up { from } => Some(score_up(&self.columns, usize::from(from))),
            Step::Talon { draws, to } => {
                Some(score_talon(&self.columns, draws, to, PER_TALON_DRAW))
            }
            Step::Down { suit, .. } => self
                .foundations
                .top(suit)
                .filter(|&card| !is_safe(&self.foundations, card))
                .map(|_| RETREAT_SCORE),
        }
    }

    fn score_run(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let hidden = self.columns.hidden(from);
        let to_empty = self.columns.is_empty(to);
        if count == self.columns.face_up(from).len() {
            return score_whole_stack(hidden, to_empty, WHOLE_RUN_SCORE);
        }
        let exposed = self.columns.cards(from)[self.columns.len(from) - count - 1];
        Some(if self.foundations.accepts(exposed) {
            EXPOSING_ACCEPTED_SCORE
        } else {
            PLAIN_RUN_SCORE
        })
    }
}
