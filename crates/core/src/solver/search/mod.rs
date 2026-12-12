//! The generic searches over a game model. A model is a compact copy of one game's rules; a
//! search walks positions, never touches the engine, and hands back the engine moves of the path.

mod beam;
mod complete;
mod poll;
mod step_buf;
mod visited;
mod weighted_best_first;

use complete::{best_first, depth_first};

pub(super) use beam::BeamConfig;
pub(super) use beam::search as beam_search;
pub(super) use best_first::Store;
pub(in crate::solver) use depth_first::search_with_table as run_depth_first_table;
pub(in crate::solver) use step_buf::StepBuf;
pub(super) use weighted_best_first::WeightedConfig;
pub(super) use weighted_best_first::search as weighted_best_first_search;

use crate::moves::Move;
use best_first::Whole;
use std::hash::Hash;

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

    /// The steps worth trying, best first. Complete: no winning line is ever left out, only
    /// reordered, so an exhausted search proves the position unwinnable.
    fn steps(&self, out: &mut StepBuf<Self::Step>);

    /// Performs `step` and every safe automatic move after it; appends the engine moves.
    fn apply(&mut self, step: Self::Step, moves: &mut Vec<Move>);

    /// The safe automatic moves of a position that did not come out of [`Model::apply`].
    fn settle(&mut self, moves: &mut Vec<Move>);

    /// The steps worth trying when a search keeps only the best `cap` of them, best first. Unlike
    /// [`Model::steps`] a model may leave steps out here, so a search that keeps only some of them
    /// can never call a position unwinnable. The default keeps the first `cap` steps; a model with
    /// a move heuristic overrides it.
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

    /// Runs the depth-first search from this settled root. High-budget depth-first families
    /// override this via [`run_depth_first_table`]; the default uses the reserved `HashSet`.
    fn search_depth_first(&self, prefix: &[Move], budget: u64, finish: Finisher) -> Searched {
        depth_first::search(self, prefix, budget, finish)
    }

    /// Runs the best-first search from this settled root. Models with a packed layout override
    /// this via [`run_stored_settled`]; the default keeps whole positions.
    fn search_best_first(&self, prefix: &[Move], budget: u64, finish: Finisher) -> Searched {
        best_first::search(self, prefix, &Whole, budget, finish)
    }
}

/// How a search ended.
pub(super) enum Outcome {
    Won(Vec<Move>),
    Exhausted,
    OutOfBudget,
    /// The caller's stop signal ended the search; it proves nothing.
    Stopped,
}

/// The outcome and the number of positions generated.
pub(super) struct Searched {
    pub(super) outcome: Outcome,
    pub(super) nodes: u64,
}

/// Which order the search expands positions in.
#[derive(Clone, Copy)]
pub(super) enum Strategy {
    DepthFirst,
    BestFirst,
}

/// What a search calls back into besides its model, both injected by the caller: `finish` gives
/// the moves that finish the game after `moves` when the engine says the rest is a certain win,
/// and `stop` says that the caller no longer wants the answer. The drivers ask `stop` every
/// [`STOP_POLL_NODES`](crate::solver::STOP_POLL_NODES) candidate children they examine.
#[derive(Clone, Copy)]
pub(super) struct Finisher<'a> {
    pub(super) finish: &'a dyn Fn(&[Move]) -> Option<Vec<Move>>,
    pub(super) stop: &'a dyn Fn() -> bool,
}

/// `start` after its safe moves, and those moves, or the answer when that is already a win.
fn settled<M: Model>(start: &M, finish: Finisher) -> Result<(M, Vec<Move>), Searched> {
    let mut root = start.clone();
    let mut prefix = Vec::new();
    root.settle(&mut prefix);
    match solution(&root, &prefix, &[], &root, finish) {
        Some(moves) => Err(Searched {
            outcome: Outcome::Won(moves),
            nodes: 1,
        }),
        None => Ok((root, prefix)),
    }
}

/// Searches from `start` with at most `budget` positions generated (the first one included).
pub(super) fn run<M: Model>(
    strategy: Strategy,
    start: &M,
    budget: u64,
    finish: Finisher,
) -> Searched {
    let (root, prefix) = match settled(start, finish) {
        Ok(settled) => settled,
        Err(won) => return won,
    };
    match strategy {
        Strategy::DepthFirst => root.search_depth_first(&prefix, budget, finish),
        Strategy::BestFirst => root.search_best_first(&prefix, budget, finish),
    }
}

/// The best-first search keeping whole positions, for tests that compare a packed store against
/// the unpacked baseline.
#[cfg(test)]
pub(super) fn run_best_first_whole<M: Model>(start: &M, budget: u64, finish: Finisher) -> Searched {
    let (root, prefix) = match settled(start, finish) {
        Ok(settled) => settled,
        Err(won) => return won,
    };
    best_first::search(&root, &prefix, &Whole, budget, finish)
}

/// The best-first search with its positions in the store `store_for` makes for the settled root.
/// A root it has no store for is searched with whole positions: more memory, the same answer.
#[cfg(test)]
pub(super) fn run_stored<M: Model, S: Store<M>>(
    start: &M,
    store_for: impl FnOnce(&M) -> Option<S>,
    budget: u64,
    finish: Finisher,
) -> Searched {
    let (root, prefix) = match settled(start, finish) {
        Ok(settled) => settled,
        Err(won) => return won,
    };
    run_stored_settled(&root, &prefix, store_for, budget, finish)
}

/// Runs a short depth-first pass of at most `dfs_budget` positions before the stored best-first
/// search, sharing `budget` and freeing the pass's visited set before best-first starts.
pub(super) fn run_depth_first_then_stored<M: Model, S: Store<M>>(
    start: &M,
    dfs_budget: u64,
    store_for: impl FnOnce(&M) -> Option<S>,
    budget: u64,
    finish: Finisher,
) -> Searched {
    let (root, prefix) = match settled(start, finish) {
        Ok(settled) => settled,
        Err(won) => return won,
    };
    let probe = depth_first::search(&root, &prefix, budget.min(dfs_budget), finish);
    if !matches!(probe.outcome, Outcome::OutOfBudget) {
        return probe;
    }
    let remaining = budget.saturating_sub(probe.nodes);
    if remaining == 0 {
        return probe;
    }
    let mut best = run_stored_settled(&root, &prefix, store_for, remaining, finish);
    best.nodes += probe.nodes;
    best
}

pub(in crate::solver) fn run_stored_settled<M: Model, S: Store<M>>(
    root: &M,
    prefix: &[Move],
    store_for: impl FnOnce(&M) -> Option<S>,
    budget: u64,
    finish: Finisher,
) -> Searched {
    match store_for(root) {
        Some(store) => best_first::search(root, prefix, &store, budget, finish),
        None => best_first::search(root, prefix, &Whole, budget, finish),
    }
}

/// The steps from the search root to node `last`, root first. `up` walks one node index to the
/// parent and the step that led there; it answers `None` past the stored nodes.
pub(super) fn path_to<S: Copy>(
    last: usize,
    mut up: impl FnMut(usize) -> Option<(usize, Option<S>)>,
) -> Vec<S> {
    let mut path = Vec::new();
    let mut at = last;
    while let Some((parent, step)) = up(at) {
        let Some(step) = step else {
            break;
        };
        path.push(step);
        at = parent;
    }
    path.reverse();
    path
}

/// The whole winning move list when `at`, reached from `root` by `steps`, is won or a forced win.
pub(super) fn solution<M: Model>(
    root: &M,
    prefix: &[Move],
    steps: &[M::Step],
    at: &M,
    finish: Finisher,
) -> Option<Vec<Move>> {
    let won = at.is_won();
    if !won && !at.may_finish() {
        return None;
    }
    let mut moves = prefix.to_vec();
    let mut state = root.clone();
    for &step in steps {
        state.apply(step, &mut moves);
    }
    if won {
        return Some(moves);
    }
    moves.extend((finish.finish)(&moves)?);
    Some(moves)
}
