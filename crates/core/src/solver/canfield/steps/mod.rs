//! The steps of a Canfield position: every direct move, the talon plays that need stock draws
//! first, and the ordered list the search walks.

mod pack;

use super::position::{COLUMNS, Position};
use crate::solver::board::{Dest, for_accepted_columns};
use crate::solver::face::Face;
use crate::solver::search::StepBuf;

/// More stock moves than a pass to its end, the turn of the waste and a whole pass can need.
pub(super) const MAX_DRAWS: u8 = 72;

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Step {
    /// The top `count` cards of a column onto another column.
    Run { from: u8, to: u8, count: u8 },
    /// The top card of a column onto its foundation.
    Up { from: u8 },
    /// The top card of the reserve.
    Reserve { to: Dest },
    /// `draws` stock moves, then the waste top to `to`. `draws` is 0 for the current waste top.
    Talon { draws: u8, to: Dest },
}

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

    fn score_step(&self, step: Step) -> Option<u32> {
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
