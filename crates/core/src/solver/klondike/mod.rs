//! Klondike for the solver (draw 1 and draw 3). The solver knows the stock order, so it solves the
//! deal as dealt: "thoroughly solvable" in the literature sense. Stock draws are not steps of their
//! own; a card of the talon is played together with the draws that bring it to the waste top.
//! Safe cards (see `is_safe`) go to the foundations at once (the talon only in draw 1: in draw 3
//! a play shifts the later triples).

#[cfg(test)]
mod exhaustive_tests;
mod heuristic;
mod layout;
mod position;
mod steps;
#[cfg(test)]
mod tests;

pub(in crate::solver) use position::Position;

use crate::game::Variant;
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver::board::{Foundations, settle_foundations, tableau, transfer};
use crate::solver::face::{Face, rank, suit};
use crate::solver::recipe::{FromStart, SolverRecipe, Start, run_from_start};
use crate::solver::search::{
    BestFirstVisited, Hooks, Model, MoveSink, NoMoves, Searched, StepBuf,
    run_depth_first_then_stored,
};
use layout::Layout;
use position::{DRAW_ONE, SUITS};
pub(in crate::solver) use steps::{Dest, Step};

/// A card of rank `r`, ace = 0, is safe only when the other foundation of its color holds at least
/// `r - PARTNER_LAG` cards. The one card it then lacks that could still be stacked there is its next
/// one, which can always go home instead.
const PARTNER_LAG: u8 = 2;

/// Positions given to the depth-first pass before best-first starts: 5,000 solves easy deals
/// without building the best-first heap and lowers Unknown on seeds 0-199 more than 2k or 10k.
const DFS_PASS_NODES: u64 = 5_000;

fn search(start: &Position, budget: u64, hooks: Hooks) -> Searched {
    run_depth_first_then_stored(start, DFS_PASS_NODES, Layout::of, budget, hooks)
}

/// A card may stay on its foundation for good when no winning line needs it as a base. Foundation
/// cards can come back, so "both cards that fit on it are home" is not enough: one of them returns
/// to host the other card of this color two ranks down, unless that one needs no base itself
/// (T-29).
pub(super) fn is_safe(foundations: &Foundations, card: Face) -> bool {
    let heights = foundations.heights();
    let needed = rank(card);
    let own = usize::from(suit(card));
    let partner = SUITS - 1 - own;
    needed <= 1
        || (heights[partner] + PARTNER_LAG >= needed
            && (0..SUITS)
                .filter(|&s| s != own && s != partner)
                .all(|s| heights[s] >= needed))
}

impl Position {
    fn settle_with(&mut self, sink: &mut impl MoveSink) {
        settle_foundations(
            &mut self.foundations,
            &mut self.columns,
            &mut self.talon,
            self.draw == DRAW_ONE,
            is_safe,
            sink,
        );
    }

    fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Run { from, to, count } => {
                let (from, to) = (usize::from(from), usize::from(to));
                sink.emit(|| transfer(tableau(from), tableau(to), count));
                self.columns.move_top(from, to, count);
            }
            Step::Up { from } => {
                let from = usize::from(from);
                if let Some(card) = self.columns.top(from) {
                    sink.emit(|| transfer(tableau(from), self.foundations.pile_for(card), 1));
                    self.columns.pop(from);
                    self.foundations.place(card);
                }
            }
            Step::Talon { draws, to } => self.play_talon(draws, to, sink),
            Step::Down { suit, to } => {
                if let Some(card) = self.foundations.top(suit) {
                    let from = self.foundations.pile_for(card);
                    sink.emit(|| transfer(from, tableau(usize::from(to)), 1));
                    self.foundations.lift(suit);
                    self.columns.push(usize::from(to), card);
                }
            }
        }
    }

    fn play_talon(&mut self, draws: u8, to: Dest, sink: &mut impl MoveSink) {
        for _ in 0..draws {
            sink.emit(|| Move::Stock);
            self.talon.draw_redeal(self.draw);
        }
        let Some(card) = self.talon.waste_top() else {
            return;
        };
        match to {
            Dest::Foundation => {
                sink.emit(|| transfer(PileRef::Waste, self.foundations.pile_for(card), 1));
                self.foundations.place(card);
            }
            Dest::Column(column) => {
                sink.emit(|| transfer(PileRef::Waste, tableau(usize::from(column)), 1));
                self.columns.push(usize::from(column), card);
            }
        }
        self.talon.pop_waste();
    }

    fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        self.play(step, sink);
        self.settle_with(sink);
    }

    /// The engine move of a direct step; talon plays carry their draws separately.
    #[cfg(test)]
    fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        let mut copy = self.clone();
        copy.play(step, &mut moves);
        moves.pop()
    }
}

impl Model for Position {
    type Step = Step;
    type Key = u128;

    const STEP_PENALTY: u32 = heuristic::PER_STEP_TAKEN;

    fn is_won(&self) -> bool {
        Position::is_won(self)
    }

    fn key(&self) -> u128 {
        Position::key(self)
    }

    fn steps(&self, out: &mut StepBuf<Step>) {
        self.ordered(out);
    }

    fn apply(&mut self, step: Step) {
        self.apply_with(step, &mut NoMoves);
    }

    fn replay(&mut self, step: Step, moves: &mut Vec<Move>) {
        self.apply_with(step, moves);
    }

    fn pack_step(step: Step) -> Option<u16> {
        step.pack()
    }

    fn unpack_step(raw: u16) -> Option<Step> {
        Step::unpack(raw)
    }

    fn settle(&mut self, moves: &mut Vec<Move>) {
        self.settle_with(moves);
    }

    fn score(&self) -> u32 {
        self.work_left()
    }

    fn may_finish(&self) -> bool {
        self.talon.is_empty() && self.columns.total_hidden() == 0
    }

    fn search_best_first<V: BestFirstVisited<Self>>(
        &self,
        prefix: &[Move],
        budget: u64,
        visited: V,
        hooks: Hooks,
    ) -> Searched {
        visited.search(self, prefix, Layout::of, budget, hooks)
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        let Variant::Klondike(draw) = start.variant else {
            return None;
        };
        Self::from_piles(draw, start.piles)
    }
}

fn search_from_start(start: &Start<'_>, budget: u64, hooks: Hooks<'_>) -> Searched {
    run_from_start::<Position>(start, budget, hooks, search)
}

/// Multi-stage depth-first + packed best-first recipe for Klondike with default node budget
/// `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    SolverRecipe::custom(budget, search_from_start)
}
