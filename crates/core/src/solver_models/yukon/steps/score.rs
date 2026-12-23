use super::super::position::Position;
use super::{Dest, Step};
use crate::solver_models::face::Face;

/// Score of a foundation card taken back: worth searching, but tried last.
const RETREAT_SCORE: u32 = 50;
/// Score of a column card going home that turns over a face-down card.
const REVEALING_UP_SCORE: u32 = 900;
/// Score of a column card going home that turns over nothing.
const PLAIN_UP_SCORE: u32 = 800;
/// Score of a talon card straight to its foundation.
const TALON_TO_FOUNDATION_SCORE: u32 = 750;
/// Score of a partial group move that exposes a card the foundation accepts.
const EXPOSING_ACCEPTED_SCORE: u32 = 700;
/// Score of a talon card onto an empty column.
const TALON_TO_EMPTY_SCORE: u32 = 650;
/// Score of a talon card onto an occupied column.
const TALON_TO_COLUMN_SCORE: u32 = 600;
/// Growing penalty for each stock draw a talon play needs first.
const PER_TALON_DRAW: u32 = 20;
/// Score of a whole-group move that reveals a face-down card, before the per-card bonus.
const REVEALING_GROUP_BASE: u32 = 1000;
/// Bonus for each face-down card a revealing whole-group move turns over.
const PER_HIDDEN_REVEALED: u32 = 30;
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
            Step::Up { from } => Some(self.score_up(usize::from(from))),
            Step::Talon { draws, to } => Some(self.score_talon(draws, to)),
            Step::Down { .. } => Some(RETREAT_SCORE),
        }
    }

    fn score_up(&self, from: usize) -> u32 {
        let reveals = self.columns.face_up(from).len() == 1 && self.columns.hidden(from) > 0;
        if reveals {
            REVEALING_UP_SCORE
        } else {
            PLAIN_UP_SCORE
        }
    }

    fn score_talon(&self, draws: u8, to: Dest) -> u32 {
        let base: u32 = match to {
            Dest::Foundation => TALON_TO_FOUNDATION_SCORE,
            Dest::Column(column) if self.columns.is_empty(usize::from(column)) => {
                TALON_TO_EMPTY_SCORE
            }
            Dest::Column(_) => TALON_TO_COLUMN_SCORE,
        };
        base.saturating_sub(PER_TALON_DRAW * u32::from(draws))
    }

    fn score_group(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let (up, hidden) = (self.columns.face_up(from), self.columns.hidden(from));
        let to_empty = self.columns.is_empty(to);
        let (rest, group) = up.split_at_checked(up.len().checked_sub(count)?)?;
        match rest.last() {
            None => score_whole_group(hidden, to_empty),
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

fn score_whole_group(hidden: u8, to_empty: bool) -> Option<u32> {
    match hidden {
        0 if to_empty => None,
        0 => Some(WHOLE_GROUP_SCORE),
        _ => Some(REVEALING_GROUP_BASE + PER_HIDDEN_REVEALED * u32::from(hidden)),
    }
}
