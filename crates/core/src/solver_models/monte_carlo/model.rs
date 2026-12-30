//! Shared-engine `Model` and `FromStart` implementation for Monte Carlo and Monte Carlo
//! Thirteens.

use super::layout::Layout;
use super::position::Position;
use super::steps::Step;
use crate::moves::Move;
use crate::solver_models::recipe::{FromStart, SolverRecipe, Start};
use crate::solver_models::search::{
    BestFirstVisited, Hooks, Model, NoMoves, Searched, StepBuf, Strategy, run_depth_first_table,
};
use crate::variant::{GameOptions, Variant};

impl Model for Position {
    type Step = Step;
    type Key = u128;

    #[inline]
    fn is_won(&self) -> bool {
        Position::is_won(self)
    }

    #[inline]
    fn key(&self) -> u128 {
        Position::key(self)
    }

    #[cfg(test)]
    fn same_state(&self, other: &Self) -> bool {
        Position::same_state(self, other)
    }

    #[inline]
    fn steps(&self, out: &mut StepBuf<Step>) {
        self.canonical_steps(out);
    }

    #[inline]
    fn apply(&mut self, step: Step) {
        self.play_with(step, &mut NoMoves);
    }

    fn replay(&mut self, step: Step, moves: &mut Vec<Move>) {
        self.play_with(step, moves);
    }

    fn pack_step(step: Step) -> Option<u16> {
        step.pack()
    }

    fn unpack_step(raw: u16) -> Option<Step> {
        Step::unpack(raw)
    }

    fn settle(&mut self, _moves: &mut Vec<Move>) {}

    #[inline]
    fn is_dead(&self) -> bool {
        super::dead::is_dead(self)
    }

    #[inline]
    fn score(&self) -> u32 {
        self.cards_left()
    }

    fn search_depth_first(&self, prefix: &[Move], budget: u64, hooks: Hooks) -> Searched {
        run_depth_first_table(self, prefix, budget, hooks)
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
        let Variant::MonteCarlo(rules) = start.variant else {
            return None;
        };
        Self::from_piles_with(rules, start.options.monte_carlo_auto_close, start.piles)
    }
}

fn covers(options: GameOptions) -> bool {
    GameOptions {
        monte_carlo_auto_close: false,
        ..options
    }
    .is_default()
}

/// Depth-first recipe with default node budget `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    SolverRecipe::complete::<Position>(Strategy::DepthFirst, budget).with_covers(covers)
}
