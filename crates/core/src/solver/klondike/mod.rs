//! Klondike for the solver (draw 1 and draw 3). The solver knows the stock order, so it solves the
//! deal as dealt: "thoroughly solvable" in the literature sense. Stock draws are not steps of their
//! own; a card of the talon is played together with the draws that bring it to the waste top.
//! Safe cards (see `is_safe`) go to the foundations at once (the talon only in draw 1: in draw 3
//! a play shifts the later triples).

#[cfg(test)]
mod exhaustive_tests;
mod heuristic;
mod layout;
mod play;
mod position;
mod steps;
#[cfg(test)]
mod tests;

use play::is_safe;
pub(in crate::solver) use position::Position;
pub(in crate::solver) use steps::{Dest, Step};

use crate::game::{GameOptions, StockPasses, Variant};
use crate::moves::Move;
use crate::solver::recipe::{FromStart, SolverRecipe, Start};
#[cfg(test)]
use crate::solver::search::HashSetVisited;
use crate::solver::search::{BestFirstVisited, Hooks, Model, NoMoves, Searched, StepBuf};
use layout::{Layout, Word, Word192};

/// Positions given to the depth-first pass before best-first starts: 5,000 solves easy deals
/// without building the best-first heap and lowers Unknown on seeds 0-199 more than 2k or 10k.
const DFS_PASS_NODES: u64 = 5_000;

#[cfg(test)]
fn search(start: &Position, budget: u64, hooks: Hooks) -> Searched {
    crate::solver::search::run_probe_then_best_first(
        start,
        DFS_PASS_NODES,
        HashSetVisited,
        budget,
        hooks,
    )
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
        if self.any_empty {
            visited.search(self, prefix, Layout::<Word192>::of, budget, hooks)
        } else {
            visited.search(self, prefix, Layout::<Word>::of, budget, hooks)
        }
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        let Variant::Klondike(draw) = start.variant else {
            return None;
        };
        let recycles = start.stock.and_then(|status| status.recycles_left);
        Self::from_piles_with(draw, start.piles, start.options, recycles)
    }
}

fn covers(options: GameOptions) -> bool {
    GameOptions {
        klondike_passes: StockPasses::Unlimited,
        klondike_any_empty: false,
        ..options
    }
    .is_default()
}

/// Multi-stage depth-first + packed best-first recipe for Klondike with default node budget
/// `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    SolverRecipe::probe_then_best_first::<Position, DFS_PASS_NODES>(budget).with_covers(covers)
}
