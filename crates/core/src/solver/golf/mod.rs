//! Golf for the solver (T-45). A position is just the column heights, the stock size and the rank
//! of the waste top, so the state space is small and the depth-first search often exhausts it:
//! a deal is then proven unwinnable.

#[cfg(test)]
mod exhaustive_tests;
mod position;
mod steps;
#[cfg(test)]
mod tests;

pub(in crate::solver) use position::Position;

use crate::games::golf::COLUMNS;
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver::recipe::{FromStart, SolverRecipe, Start};
use crate::solver::search::{
    Hooks, Model, MoveSink, NoMoves, Searched, StepBuf, Strategy, run_depth_first_table,
};
use crate::solver::waste::play_step;
pub(in crate::solver) use steps::Step;

impl Position {
    fn play_step(&mut self, step: Step, sink: &mut impl MoveSink) {
        play_step(self, step, PileRef::Tableau, Self::draw, Self::play, sink);
    }

    #[cfg(test)]
    fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        self.clone().play_step(step, &mut moves);
        moves.pop()
    }
}

impl Model for Position {
    type Step = Step;
    type Key = u32;

    fn is_won(&self) -> bool {
        Position::is_won(self)
    }

    fn key(&self) -> u32 {
        Position::key(self)
    }

    fn steps(&self, out: &mut StepBuf<Step>) {
        self.ordered(out);
    }

    fn apply(&mut self, step: Step) {
        self.play_step(step, &mut NoMoves);
    }

    fn replay(&mut self, step: Step, moves: &mut Vec<Move>) {
        self.play_step(step, moves);
    }

    fn pack_step(step: Step) -> Option<u16> {
        step.pack_with(COLUMNS)
    }

    fn unpack_step(raw: u16) -> Option<Step> {
        Step::unpack_with(COLUMNS, raw)
    }

    fn settle(&mut self, _moves: &mut Vec<Move>) {}

    fn is_dead(&self) -> bool {
        Position::is_dead(self)
    }

    fn search_depth_first(&self, prefix: &[Move], budget: u64, hooks: Hooks) -> Searched {
        run_depth_first_table(self, prefix, budget, hooks)
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        Self::from_piles(start.piles)
    }
}

/// Depth-first recipe for Golf with default node budget `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    SolverRecipe::complete::<Position>(Strategy::DepthFirst, budget)
}
