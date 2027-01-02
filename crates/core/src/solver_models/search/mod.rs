//! The generic searches over a game model. A model is a compact copy of one game's rules; a
//! search walks positions, never touches the engine, and hands back the engine moves of the path.

mod beam;
mod complete;
#[cfg(test)]
mod completeness_tests;
mod poll;
#[cfg(test)]
mod quick_pass_tests;
mod step_bits;
mod step_buf;
mod store;
#[cfg(test)]
mod store_tests;
mod visited;
mod weighted_best_first;

pub use poll::STOP_POLL_NODES;

pub(super) use beam::BeamConfig;
pub(super) use beam::search as beam_search;
pub(in crate::solver_models) use complete::{
    BestFirstVisited, Exhausted, HashSetVisited, run, run_best_first_table, run_depth_first_table,
    run_probe_then_best_first, run_pruned, run_quick_then_complete,
};
#[cfg(test)]
pub(super) use complete::{run_best_first_whole, run_stored};
pub(in crate::solver_models) use step_bits::{
    Field, pack_draw_or_play, pack_run, unpack_draw_or_play, unpack_run,
};
pub(in crate::solver_models) use step_buf::StepBuf;
pub(in crate::solver_models) use store::StateCodec;
pub(in crate::solver_models) use visited::VisitedKey;
pub(super) use weighted_best_first::WeightedConfig;
pub(super) use weighted_best_first::search as weighted_best_first_search;

use crate::moves::Move;
use std::hash::Hash;

/// Receives engine [`Move`]s during a transition. Hot search paths pass [`NoMoves`]; cold replay
/// passes `&mut Vec<Move>`.
pub(in crate::solver_models) trait MoveSink {
    fn emit(&mut self, mv: impl FnOnce() -> Move);
}

/// Zero-sized sink that discards moves without evaluating the closure.
pub(in crate::solver_models) struct NoMoves;

impl MoveSink for NoMoves {
    #[inline]
    fn emit(&mut self, _mv: impl FnOnce() -> Move) {}
}

impl MoveSink for Vec<Move> {
    #[inline]
    fn emit(&mut self, mv: impl FnOnce() -> Move) {
        self.push(mv());
    }
}

/// One game as the solver sees it. Positions are small, `Clone` and hashed canonically.
pub(super) trait Model: Clone {
    /// One edge of the search; may stand for several engine moves (a stock draw run and a play).
    type Step: Copy;

    type Key: Eq + Hash;

    /// What every step on the way to a position adds to its [`Model::score`] in the best-first
    /// search. With 0 the search is greedy; more makes it prefer short lines.
    const STEP_PENALTY: u32 = 0;

    fn is_won(&self) -> bool;

    /// The canonical key: equal for positions that differ only by equivalent permutations.
    fn key(&self) -> Self::Key;

    /// Logical table equality across positions built from different search roots. Defaults to
    /// comparing [`Model::key`]; models with root-relative keys override it.
    #[cfg(test)]
    fn same_state(&self, other: &Self) -> bool {
        self.key() == other.key()
    }

    /// The steps worth trying, best first. Complete: no winning line is ever left out, only
    /// reordered, so an exhausted search proves the position unwinnable.
    fn steps(&self, out: &mut StepBuf<Self::Step>);

    /// Performs `step` and every safe automatic move on the solver state (hot path; builds no moves).
    fn apply(&mut self, step: Self::Step);

    /// Performs `step` and every safe automatic move, appending the engine moves (cold path).
    fn replay(&mut self, step: Self::Step, moves: &mut Vec<Move>);

    /// Encodes `step` into a 16-bit code for compact node storage, or `None` if a field is out of
    /// range.
    fn pack_step(step: Self::Step) -> Option<u16>;

    /// Decodes a 16-bit step code produced by [`Model::pack_step`], or `None` if invalid.
    fn unpack_step(raw: u16) -> Option<Self::Step>;

    /// The safe automatic moves of a position that did not come out of [`Model::apply`].
    fn settle(&mut self, moves: &mut Vec<Move>);

    /// The steps worth trying when a search keeps only the best `cap` of them, best first. Unlike
    /// [`Model::steps`] a model may leave steps out here, so a search that keeps only some of them
    /// can never call a position unwinnable. The default keeps the first `cap` steps; a model with
    /// a move heuristic overrides it, and may add one step that must not compete for a place (the
    /// deal of Spider).
    fn ranked_steps(&self, cap: usize, out: &mut StepBuf<Self::Step>) {
        out.clear();
        self.steps(out);
        out.truncate(cap);
    }

    /// A cheap test that the engine's `forced_finish` will certainly finish this position.
    fn may_finish(&self) -> bool {
        false
    }

    /// An estimate of the work left, lower is closer to a win. Used by the best-first searches.
    fn score(&self) -> u32 {
        0
    }

    /// True when no move can ever reach a win from this position.
    fn is_dead(&self) -> bool {
        false
    }

    /// Runs the depth-first search; the root is settled and alive. High-budget depth-first
    /// families override this via [`run_depth_first_table`]; the default uses the reserved
    /// `HashSet`.
    fn search_depth_first(&self, prefix: &[Move], budget: u64, hooks: Hooks) -> Searched {
        complete::search_depth_first_default(self, prefix, budget, hooks)
    }

    /// Runs the best-first search with the recipe's visited-set driver; the root is settled and
    /// alive. Models with a packed layout override this to pass their codec to `visited.search`;
    /// the default keeps whole positions.
    fn search_best_first<V: BestFirstVisited<Self>>(
        &self,
        prefix: &[Move],
        budget: u64,
        visited: V,
        hooks: Hooks,
    ) -> Searched {
        complete::search_best_first_default(self, prefix, budget, visited, hooks)
    }
}

/// A model that also has a smaller search, which may miss a win. What the quick search wins is won;
/// what it does not win must be searched again with the model itself.
pub(super) trait QuickPass: Model {
    /// This position as the quick search takes it, or `None` when the complete search is just as
    /// small.
    fn quick(&self) -> Option<Self>;
}

/// How a search ended. [`Outcome::Exhausted`] carries a proof token constructible only inside
/// `search::complete`, so pruned drivers and plans cannot build it.
pub(crate) enum Outcome {
    Won(Vec<Move>),
    Exhausted(Exhausted),
    OutOfBudget,
    /// The caller's stop signal ended the search; it proves nothing.
    Stopped,
}

pub(crate) struct Searched {
    pub(crate) outcome: Outcome,
    pub(crate) nodes: u64,
}

/// How a pruned search ended. It has no `Exhausted` variant: a search that drops steps or beam
/// candidates can never prove a position unwinnable.
pub(in crate::solver_models) enum PrunedOutcome {
    Won(Vec<Move>),
    OutOfBudget,
    /// The caller's stop signal ended the search; it proves nothing.
    Stopped,
}

pub(in crate::solver_models) struct PrunedSearched {
    pub(in crate::solver_models) outcome: PrunedOutcome,
    pub(in crate::solver_models) nodes: u64,
}

impl PrunedSearched {
    pub(super) fn into_searched(self) -> Searched {
        let outcome = match self.outcome {
            PrunedOutcome::Won(moves) => Outcome::Won(moves),
            PrunedOutcome::OutOfBudget => Outcome::OutOfBudget,
            PrunedOutcome::Stopped => Outcome::Stopped,
        };
        Searched {
            outcome,
            nodes: self.nodes,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Strategy {
    DepthFirst,
    BestFirst,
}

/// What a search calls back into besides its model, both injected by the caller: `finish` gives
/// the moves that finish the game after `moves` when the engine says the rest is a certain win,
/// and `stop` says that the caller no longer wants the answer. The drivers ask `stop` every
/// [`STOP_POLL_NODES`] candidate children they examine.
#[derive(Clone, Copy)]
pub(crate) struct Hooks<'a> {
    pub(crate) finish: &'a dyn Fn(&[Move]) -> Option<Vec<Move>>,
    pub(crate) stop: &'a dyn Fn() -> bool,
}

/// The whole winning move list when `at`, reached from `root` by `steps`, is won or a forced win.
pub(super) fn solution<M: Model>(
    root: &M,
    prefix: &[Move],
    steps: &[M::Step],
    at: &M,
    hooks: Hooks,
) -> Option<Vec<Move>> {
    let won = at.is_won();
    if !won && !at.may_finish() {
        return None;
    }
    let mut moves = prefix.to_vec();
    let mut state = root.clone();
    for &step in steps {
        state.replay(step, &mut moves);
    }
    if won {
        return Some(moves);
    }
    moves.extend((hooks.finish)(&moves)?);
    Some(moves)
}
