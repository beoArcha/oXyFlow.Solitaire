//! The Yukon family for the solver: Yukon, Russian Solitaire, Alaska, Moosehide and Australian
//! Patience. The solver knows the face-down cards and the stock order, so it solves the deal as
//! dealt, as the Klondike solver does (T-29). Any face-up card moves with every card above it; a
//! safe card (see `is_safe`) goes to its foundation at once; the building rule decides which cards
//! those are. Australian Patience plays a waste card
//! together with the stock draws that bring it to the waste top, and never redeals.

#[cfg(test)]
mod exhaustive_tests;
mod heuristic;
mod layout;
mod play;
mod position;
mod steps;
#[cfg(test)]
mod tests;

pub(in crate::solver) use position::Position;

use crate::game::{GameOptions, Variant, YukonRules};
use crate::moves::Move;
use crate::rules::BuildRule;
use crate::solver::recipe::{FromStart, SolverRecipe, Start};
use crate::solver::search::{BestFirstVisited, Hooks, Model, NoMoves, Searched, StepBuf, Strategy};
use layout::{Layout128, Layout192};
use position::COLUMNS;
pub(in crate::solver) use steps::{Dest, Step};

impl Model for Position {
    type Step = Step;
    type Key = u128;

    const STEP_PENALTY: u32 = heuristic::PER_STEP_TAKEN;

    fn is_won(&self) -> bool {
        self.foundations.are_full()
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

    /// With every card face up and no talon left, columns that never rise from the bottom up are
    /// cleared by the engine's finish: the lowest card left is always on top of its column.
    fn may_finish(&self) -> bool {
        self.talon.is_empty()
            && (0..COLUMNS)
                .all(|column| self.columns.hidden(column) == 0 && self.is_descending(column))
    }

    fn search_best_first<V: BestFirstVisited<Self>>(
        &self,
        prefix: &[Move],
        budget: u64,
        visited: V,
        hooks: Hooks,
    ) -> Searched {
        match (self.build(), self.talon.is_empty()) {
            (BuildRule::DownSameSuit, true) => {
                visited.search(self, prefix, Layout128::<false>::of, budget, hooks)
            }
            (BuildRule::DownSameSuit, false) => {
                visited.search(self, prefix, Layout128::<true>::of, budget, hooks)
            }
            (
                BuildRule::DownAlternating | BuildRule::UpOrDownSameSuit | BuildRule::DownOtherSuit,
                true,
            ) => visited.search(self, prefix, Layout192::of, budget, hooks),
            (
                BuildRule::DownAlternating | BuildRule::UpOrDownSameSuit | BuildRule::DownOtherSuit,
                false,
            ) => visited.search(self, prefix, |_| Option::<Layout192>::None, budget, hooks),
        }
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        let Variant::Yukon(rules) = start.variant else {
            return None;
        };
        Self::from_piles(rules, start.piles)
    }
}

/// Depth-first probe budget run before best-first on the multi-parent hidden-card variants
/// (Classic, Alaska, Moosehide): solves easy deals without allocating the best-first heap and
/// keeps deals won quickly by depth-first.
const DFS_PROBE_NODES: u64 = 5_000;

fn covers(options: GameOptions) -> bool {
    options.is_default()
}

/// Best-first search recipe for a Yukon-family variant with default node budget `budget`:
/// Australian Patience uses a flat visited table for its 300,000-node budget, Russian uses plain
/// best-first, and the multi-parent hidden-card variants run a 5,000-node depth-first probe first.
pub(crate) const fn recipe(rules: YukonRules, budget: u64) -> SolverRecipe {
    match rules {
        YukonRules::Australian => SolverRecipe::best_first_table::<Position>(budget),
        YukonRules::Russian => SolverRecipe::complete::<Position>(Strategy::BestFirst, budget),
        YukonRules::Classic | YukonRules::Alaska | YukonRules::Moosehide => {
            SolverRecipe::probe_then_best_first::<Position, DFS_PROBE_NODES>(budget)
        }
    }
    .with_covers(covers)
}
