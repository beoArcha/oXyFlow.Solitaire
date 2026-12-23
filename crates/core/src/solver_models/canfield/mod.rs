//! Canfield for the solver, in every combination of its two options. Ranks count from the base
//! rank of the deal (see `position.rs`), stock draws belong to the play of the card they bring up,
//! and an emptied column takes the top reserve card at once, as in the engine.

#[cfg(test)]
mod exhaustive_tests;
mod heuristic;
mod layout;
mod play;
mod position;
mod steps;
#[cfg(test)]
mod tests;

pub(in crate::solver_models) use position::Position;
pub(in crate::solver_models) use steps::Step;

use crate::moves::Move;
use crate::solver_models::recipe::{FromStart, SolverRecipe, Start, always_heavy};
use crate::solver_models::search::{BestFirstVisited, Hooks, Model, NoMoves, Searched, StepBuf};
use crate::variant::{GameOptions, Variant};
use layout::Layout;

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
        matches!(start.variant, Variant::Canfield).then_some(())?;
        Self::from_piles(start.piles, start.options)
    }
}

fn covers(options: GameOptions) -> bool {
    GameOptions {
        canfield_draw_one: false,
        canfield_partial_move: false,
        ..options
    }
    .is_default()
}

/// Complete packed best-first recipe with a flat visited table for Canfield with default node
/// budget `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    SolverRecipe::best_first_table::<Position>(budget)
        .with_covers(covers)
        .with_heavy(always_heavy)
}
