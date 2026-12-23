use super::super::is_safe;
use super::super::position::Position;
use super::{Dest, Step};

/// Score of a foundation card taken back: worth searching, but tried last.
const RETREAT_SCORE: u32 = 50;
/// Score of a column card going home that turns over a face-down card.
const REVEALING_UP_SCORE: u32 = 900;
/// Score of a column card going home that turns over nothing.
const PLAIN_UP_SCORE: u32 = 800;
/// Score of a talon card straight to its foundation.
const TALON_TO_FOUNDATION_SCORE: u32 = 750;
/// Score of a partial run move that exposes a card the foundation accepts.
const EXPOSING_ACCEPTED_SCORE: u32 = 700;
/// Score of a talon card onto an empty column.
const TALON_TO_EMPTY_SCORE: u32 = 650;
/// Score of a talon card onto an occupied column.
const TALON_TO_COLUMN_SCORE: u32 = 600;
/// Score of a whole-column move that reveals a face-down card, before the per-card bonus.
const REVEALING_RUN_BASE: u32 = 1000;
/// Bonus for each face-down card a revealing whole-column move turns over.
const PER_HIDDEN_REVEALED: u32 = 30;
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
            Step::Up { from } => Some(self.score_up(usize::from(from))),
            Step::Talon { draws, to } => Some(self.score_talon(draws, to)),
            Step::Down { suit, .. } => self
                .foundations
                .top(suit)
                .filter(|&card| !is_safe(&self.foundations, card))
                .map(|_| RETREAT_SCORE),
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
        base.saturating_sub(u32::from(draws))
    }

    fn score_run(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let hidden = self.columns.hidden(from);
        let whole = count == self.columns.face_up(from).len();
        let to_empty = self.columns.is_empty(to);
        if whole && to_empty && hidden == 0 {
            return None;
        }
        if whole && hidden > 0 {
            return Some(REVEALING_RUN_BASE + PER_HIDDEN_REVEALED * u32::from(hidden));
        }
        if whole {
            return Some(WHOLE_RUN_SCORE);
        }
        let exposed = self.columns.cards(from)[self.columns.len(from) - count - 1];
        Some(if self.foundations.accepts(exposed) {
            EXPOSING_ACCEPTED_SCORE
        } else {
            PLAIN_RUN_SCORE
        })
    }
}
