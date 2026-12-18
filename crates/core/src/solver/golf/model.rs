//! The Golf solver model and its depth-first recipe.

use super::covers;
use super::position::Position;
use crate::games::golf::COLUMNS;
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver::recipe::{FromStart, SolverRecipe, Start};
use crate::solver::search::{
    Hooks, Model, MoveSink, NoMoves, Searched, StepBuf, run_depth_first_table,
};
#[cfg(test)]
use crate::solver::waste::engine_move;
use crate::solver::waste::{Step, depth_first_recipe, play_step};

impl Position {
    #[inline]
    fn play_step(&mut self, step: Step, sink: &mut impl MoveSink) {
        play_step(self, step, PileRef::Tableau, Self::draw, Self::play, sink);
    }

    #[cfg(test)]
    pub(super) fn engine_move(&self, step: Step) -> Option<Move> {
        engine_move(self, step, PileRef::Tableau, Self::draw, Self::play)
    }
}

impl Model for Position {
    type Step = Step;
    type Key = u32;

    #[inline]
    fn is_won(&self) -> bool {
        Position::is_won(self)
    }

    #[inline]
    fn key(&self) -> u32 {
        Position::key(self)
    }

    #[inline]
    fn steps(&self, out: &mut StepBuf<Step>) {
        self.ordered(out);
    }

    #[inline]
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

    #[inline]
    fn is_dead(&self) -> bool {
        Position::is_dead(self)
    }

    fn search_depth_first(&self, prefix: &[Move], budget: u64, hooks: Hooks) -> Searched {
        run_depth_first_table(self, prefix, budget, hooks)
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        Self::from_piles_with(start.piles, start.options)
    }
}

/// Depth-first recipe with default node budget `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    depth_first_recipe::<Position>(budget, covers)
}
