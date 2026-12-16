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
use crate::solver::face::{Face, rank, suit};
use crate::solver::recipe::{FromStart, SolverRecipe, Start, run_from_start};
use crate::solver::search::{
    BestFirstVisited, Hooks, Model, MoveSink, NoMoves, Searched, StepBuf,
    run_depth_first_then_stored,
};
use layout::Layout;
use position::{COLUMNS, DRAW_ONE, SUITS};
pub(in crate::solver) use steps::{Dest, Step};

/// A card of rank `r`, ace = 0, is safe only when the other foundation of its color holds at least
/// `r - PARTNER_LAG` cards. The one card it then lacks that could still be stacked there is its next
/// one, which can always go home instead.
const PARTNER_LAG: u8 = 2;

fn tableau(column: usize) -> PileRef {
    PileRef::Tableau(u8::try_from(column).unwrap_or(u8::MAX))
}

fn transfer(from: PileRef, to: PileRef, count: usize) -> Move {
    Move::Transfer {
        from,
        to,
        count: u8::try_from(count).unwrap_or(u8::MAX),
    }
}

/// Positions given to the depth-first pass before best-first starts: 5,000 solves easy deals
/// without building the best-first heap and lowers Unknown on seeds 0-199 more than 2k or 10k.
const DFS_PASS_NODES: u64 = 5_000;

fn search(start: &Position, budget: u64, hooks: Hooks) -> Searched {
    run_depth_first_then_stored(start, DFS_PASS_NODES, Layout::of, budget, hooks)
}

impl Position {
    /// A card may stay on its foundation for good when no winning line needs it as a base.
    /// Foundation cards can come back, so "both cards that fit on it are home" is not enough: one
    /// of them returns to host the other card of this color two ranks down, unless that one needs
    /// no base itself (T-29).
    fn is_safe(&self, card: Face) -> bool {
        let needed = rank(card);
        let own = usize::from(suit(card));
        let partner = SUITS - 1 - own;
        needed <= 1
            || (self.found[partner] + PARTNER_LAG >= needed
                && (0..SUITS)
                    .filter(|&s| s != own && s != partner)
                    .all(|s| self.found[s] >= needed))
    }

    fn foundation_move(&self, from: PileRef, card: Face) -> Move {
        let to = PileRef::Foundation(self.foundation_index(card));
        transfer(from, to, 1)
    }

    fn settle_once(&mut self, sink: &mut impl MoveSink) -> bool {
        if self.draw == DRAW_ONE
            && let Some(card) = self.talon.waste_top()
            && self.foundation_accepts(card)
            && self.is_safe(card)
        {
            sink.emit(|| self.foundation_move(PileRef::Waste, card));
            self.talon.pop_waste();
            self.place_home(card);
            return true;
        }
        for column in 0..COLUMNS {
            let Some(card) = self.top(column) else {
                continue;
            };
            if self.foundation_accepts(card) && self.is_safe(card) {
                sink.emit(|| self.foundation_move(tableau(column), card));
                self.pop(column);
                self.place_home(card);
                return true;
            }
        }
        false
    }

    fn settle_with(&mut self, sink: &mut impl MoveSink) {
        while self.settle_once(sink) {}
    }

    fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Run { from, to, count } => {
                let (from, to, count) = (usize::from(from), usize::from(to), usize::from(count));
                sink.emit(|| transfer(tableau(from), tableau(to), count));
                self.move_run(from, to, count);
            }
            Step::Up { from } => {
                let from = usize::from(from);
                if let Some(card) = self.top(from) {
                    sink.emit(|| self.foundation_move(tableau(from), card));
                    self.pop(from);
                    self.place_home(card);
                }
            }
            Step::Talon { draws, to } => self.play_talon(draws, to, sink),
            Step::Down { suit, to } => {
                let suit = usize::from(suit);
                if let Some(card) = self.foundation_top(suit) {
                    sink.emit(|| {
                        let from = PileRef::Foundation(self.foundation_slot(suit));
                        transfer(from, tableau(usize::from(to)), 1)
                    });
                    self.lift_home(suit);
                    self.push(usize::from(to), card);
                }
            }
        }
    }

    fn play_talon(&mut self, draws: u8, to: Dest, sink: &mut impl MoveSink) {
        for _ in 0..draws {
            sink.emit(|| Move::Stock);
            self.talon.draw(self.draw);
        }
        let Some(card) = self.talon.waste_top() else {
            return;
        };
        match to {
            Dest::Foundation => {
                sink.emit(|| self.foundation_move(PileRef::Waste, card));
                self.place_home(card);
            }
            Dest::Column(column) => {
                sink.emit(|| transfer(PileRef::Waste, tableau(usize::from(column)), 1));
                self.push(usize::from(column), card);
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
        self.talon.is_empty() && self.hidden.iter().all(|&hidden| hidden == 0)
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
