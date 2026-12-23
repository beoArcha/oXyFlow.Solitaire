//! The Scorpion family for the solver: Scorpion, Wasp and Three Blind Mice.
//!
//! Columns build down in the same suit, any face-up card moves with every card above it, complete
//! king-to-ace runs collect automatically to the foundations, and the three-card stock of Scorpion
//! and Wasp may be dealt onto the first three columns at any time.

mod dead;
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
use crate::solver_models::search::{
    BestFirstVisited, Hooks, Model, NoMoves, Searched, StepBuf, Strategy,
};
use crate::variant::{ScorpionRules, Variant};
use layout::{ClassicLayout, MiceLayout, WaspLayout};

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

    fn settle(&mut self, _moves: &mut Vec<Move>) {}

    fn score(&self) -> u32 {
        self.work_left()
    }

    fn may_finish(&self) -> bool {
        Position::may_finish(self)
    }

    fn is_dead(&self) -> bool {
        Position::is_dead(self)
    }

    fn search_best_first<V: BestFirstVisited<Self>>(
        &self,
        prefix: &[Move],
        budget: u64,
        visited: V,
        hooks: Hooks,
    ) -> Searched {
        match self.rules() {
            ScorpionRules::Classic => {
                visited.search(self, prefix, ClassicLayout::of, budget, hooks)
            }
            ScorpionRules::Wasp => visited.search(self, prefix, WaspLayout::of, budget, hooks),
            ScorpionRules::ThreeBlindMice => {
                visited.search(self, prefix, MiceLayout::of, budget, hooks)
            }
        }
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        let Variant::Scorpion(rules) = start.variant else {
            return None;
        };
        Self::from_piles(rules, start.piles)
    }
}

/// Complete packed best-first search recipe for a Scorpion-family variant with default node budget
/// `budget`: Scorpion and Three Blind Mice use a flat visited table for their 400,000-node budget
/// (heavy); Wasp uses a reserved `HashSet` for its light 100,000-node budget.
pub(crate) const fn recipe(rules: ScorpionRules, budget: u64) -> SolverRecipe {
    match rules {
        ScorpionRules::Classic | ScorpionRules::ThreeBlindMice => {
            SolverRecipe::best_first_table::<Position>(budget).with_heavy(always_heavy)
        }
        ScorpionRules::Wasp => SolverRecipe::complete::<Position>(Strategy::BestFirst, budget),
    }
}
