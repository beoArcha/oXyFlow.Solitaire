//! Pyramid for the solver (Relaxed and Classic). The pyramid is a 28-bit mask and the talon a
//! 24-bit presence mask over the root order, so every position fits in one exact 59-bit `u64`.
//! Lone kings are removed at once (nothing can need a king); every other removal and the stock
//! move are steps, removals first. Relaxed uses best-first with the exact 64-bit store; Classic
//! stays depth-first and usually exhausts its smaller space.

mod dead;
mod heuristic;
mod layout;
mod position;
mod steps;
#[cfg(test)]
mod tests;

pub(in crate::solver) use position::{Position, Slot};

use crate::game::{PyramidRules, Variant};
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver::recipe::{FromStart, SolverRecipe, Start};
use crate::solver::search::{
    BestFirstVisited, Hooks, Model, MoveSink, NoMoves, Searched, StepBuf, Strategy,
    run_depth_first_table,
};
use layout::Layout;
use position::PLACES;
pub(in crate::solver) use steps::Step;

fn pile(slot: Slot) -> PileRef {
    match slot {
        Slot::Stock => PileRef::Stock,
        Slot::Waste => PileRef::Waste,
        Slot::Pyramid(at) => {
            let (row, index) = PLACES.get(usize::from(at)).copied().unwrap_or((0, 0));
            PileRef::Pyramid { row, index }
        }
    }
}

impl Position {
    fn remove(&mut self, first: Slot, second: Option<Slot>, sink: &mut impl MoveSink) {
        sink.emit(|| Move::Remove {
            first: pile(first),
            second: second.map(pile),
        });
        self.take(first);
        if let Some(second) = second {
            self.take(second);
        }
    }

    fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Draw => {
                sink.emit(|| Move::Stock);
                self.draw();
            }
            Step::Remove { first, second } => self.remove(first, second, sink),
        }
    }

    /// Nothing is removed from a won table: the engine refuses every move then, even a king that
    /// the winning removal uncovers.
    fn settle_with(&mut self, sink: &mut impl MoveSink) {
        while !self.is_won() {
            let king = self
                .available()
                .items()
                .iter()
                .find(|&&(_, value)| value == position::KING_VALUE)
                .map(|&(slot, _)| slot);
            let Some(slot) = king else {
                return;
            };
            self.remove(slot, None, sink);
        }
    }

    fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        self.play(step, sink);
        self.settle_with(sink);
    }

    /// The engine move of a step, for the tests.
    #[cfg(test)]
    fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        self.clone().play(step, &mut moves);
        moves.pop()
    }
}

impl Model for Position {
    type Step = Step;
    type Key = u64;

    const STEP_PENALTY: u32 = heuristic::PER_STEP_TAKEN;

    fn is_won(&self) -> bool {
        Position::is_won(self)
    }

    fn key(&self) -> u64 {
        Position::key(self)
    }

    #[cfg(test)]
    fn same_state(&self, other: &Self) -> bool {
        Position::same_state(self, other)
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

    fn is_dead(&self) -> bool {
        Position::is_dead(self)
    }

    fn score(&self) -> u32 {
        self.work_left()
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
        let Variant::Pyramid(rules) = start.variant else {
            return None;
        };
        let recycles = start.stock.and_then(|status| status.recycles_left);
        Self::from_piles(rules, start.piles, recycles.unwrap_or(0))
    }
}

/// Search recipe for Pyramid: best-first with a visited table for Relaxed, depth-first for
/// Classic, both with default node budget `budget`.
pub(crate) const fn recipe(rules: PyramidRules, budget: u64) -> SolverRecipe {
    match rules {
        PyramidRules::Relaxed => SolverRecipe::best_first_table::<Position>(budget),
        PyramidRules::Classic => SolverRecipe::complete::<Position>(Strategy::DepthFirst, budget),
    }
}
