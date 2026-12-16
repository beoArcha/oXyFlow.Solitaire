//! Complete search drivers whose exhausted search proves a position unwinnable, together with
//! the shared root gate that settles a position and rejects provably dead roots.

mod best_first;
mod depth_first;

pub(in crate::solver) use depth_first::search_with_table as run_depth_first_table;

use super::store::{StateCodec, Whole};
use super::visited::VisitedKey;
use super::{
    Hooks, Model, Outcome, PrunedSearched, Searched, Strategy, poll, solution, step_buf, store,
    visited,
};
use crate::moves::Move;

/// Proof token constructible only inside `search::complete`, so pruned drivers and plans cannot
/// build [`Outcome::Exhausted`].
pub(in crate::solver) struct Exhausted(());

fn exhausted() -> Outcome {
    Outcome::Exhausted(Exhausted(()))
}

fn dead_root() -> Searched {
    Searched {
        outcome: exhausted(),
        nodes: 1,
    }
}

/// `start` after its safe moves, and those moves, or the answer when it is already won or dead.
fn settled<M: Model>(start: &M, hooks: Hooks) -> Result<(M, Vec<Move>), Searched> {
    let mut root = start.clone();
    let mut prefix = Vec::new();
    root.settle(&mut prefix);
    if let Some(moves) = solution(&root, &prefix, &[], &root, hooks) {
        return Err(Searched {
            outcome: Outcome::Won(moves),
            nodes: 1,
        });
    }
    if root.is_dead() {
        return Err(dead_root());
    }
    Ok((root, prefix))
}

/// Default depth-first driver for [`Model::search_depth_first`]; the root is settled and alive.
pub(super) fn search_depth_first_default<M: Model>(
    root: &M,
    prefix: &[Move],
    budget: u64,
    hooks: Hooks,
) -> Searched {
    depth_first::search(root, prefix, budget, hooks)
}

/// Visited-set backing chosen by a recipe for best-first search, letting each model supply only
/// its state codec without hardcoding `HashSet` or [`visited::VisitedTable`].
pub(in crate::solver) trait BestFirstVisited<M: Model> {
    fn search<C: StateCodec<M>>(
        self,
        root: &M,
        prefix: &[Move],
        codec_for: impl FnOnce(&M) -> Option<C>,
        budget: u64,
        hooks: Hooks,
    ) -> Searched;
}

/// Reserved `HashSet` visited set for moderate-budget best-first searches.
pub(in crate::solver) struct HashSetVisited;

/// Flat open-addressed [`visited::VisitedTable`] for high-budget best-first searches.
pub(in crate::solver) struct TableVisited;

impl<M: Model> BestFirstVisited<M> for HashSetVisited {
    fn search<C: StateCodec<M>>(
        self,
        root: &M,
        prefix: &[Move],
        codec_for: impl FnOnce(&M) -> Option<C>,
        budget: u64,
        hooks: Hooks,
    ) -> Searched {
        run_stored_settled(root, prefix, codec_for, budget, hooks)
    }
}

impl<M: Model> BestFirstVisited<M> for TableVisited
where
    M::Key: VisitedKey,
{
    fn search<C: StateCodec<M>>(
        self,
        root: &M,
        prefix: &[Move],
        codec_for: impl FnOnce(&M) -> Option<C>,
        budget: u64,
        hooks: Hooks,
    ) -> Searched {
        run_stored_table_settled(root, prefix, codec_for, budget, hooks)
    }
}

/// Default best-first driver for [`Model::search_best_first`]; the root is settled and alive.
pub(super) fn search_best_first_default<M: Model, V: BestFirstVisited<M>>(
    root: &M,
    prefix: &[Move],
    budget: u64,
    visited: V,
    hooks: Hooks,
) -> Searched {
    visited.search(root, prefix, |_| Option::<Whole>::None, budget, hooks)
}

/// Searches from `start` with at most `budget` positions generated (the first one included).
pub(in crate::solver) fn run<M: Model>(
    strategy: Strategy,
    start: &M,
    budget: u64,
    hooks: Hooks,
) -> Searched {
    let (root, prefix) = match settled(start, hooks) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    match strategy {
        Strategy::DepthFirst => root.search_depth_first(&prefix, budget, hooks),
        Strategy::BestFirst => root.search_best_first(&prefix, budget, HashSetVisited, hooks),
    }
}

/// Best-first search backed by [`visited::VisitedTable`], entering through the shared root gate.
pub(in crate::solver) fn run_best_first_table<M>(start: &M, budget: u64, hooks: Hooks) -> Searched
where
    M: Model,
    M::Key: VisitedKey,
{
    let (root, prefix) = match settled(start, hooks) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    root.search_best_first(&prefix, budget, TableVisited, hooks)
}

/// Runs a short depth-first pass of at most `dfs_budget` positions before best-first search with
/// `visited`, sharing `budget` and freeing the pass's visited set before best-first starts.
pub(in crate::solver) fn run_probe_then_best_first<M: Model, V: BestFirstVisited<M>>(
    start: &M,
    dfs_budget: u64,
    visited: V,
    budget: u64,
    hooks: Hooks,
) -> Searched {
    let (root, prefix) = match settled(start, hooks) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    let probe = depth_first::search(&root, &prefix, budget.min(dfs_budget), hooks);
    match probe.outcome {
        Outcome::OutOfBudget => {}
        Outcome::Won(_) | Outcome::Exhausted(_) | Outcome::Stopped => return probe,
    }
    let remaining = budget.saturating_sub(probe.nodes);
    if remaining == 0 {
        return probe;
    }
    let mut best = root.search_best_first(&prefix, remaining, visited, hooks);
    best.nodes += probe.nodes;
    best
}

/// Runs a pruned search plan from `start` after the shared settle, win and dead-root gate. Only
/// that gate can produce [`Outcome::Exhausted`]; the plan returns [`PrunedSearched`].
pub(in crate::solver) fn run_pruned<M: Model>(
    start: &M,
    budget: u64,
    hooks: Hooks,
    plan: impl FnOnce(&M, &[Move], u64, Hooks) -> PrunedSearched,
) -> Searched {
    let (root, prefix) = match settled(start, hooks) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    if budget <= 1 {
        return Searched {
            outcome: Outcome::OutOfBudget,
            nodes: budget.min(1),
        };
    }
    plan(&root, &prefix, budget, hooks).into_searched()
}

/// The best-first search keeping whole positions, for tests that compare a packed store against
/// the unpacked baseline.
#[cfg(test)]
pub(in crate::solver) fn run_best_first_whole<M: Model>(
    start: &M,
    budget: u64,
    hooks: Hooks,
) -> Searched {
    let (root, prefix) = match settled(start, hooks) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    best_first::search(&root, &prefix, &Whole, budget, hooks)
}

/// The best-first search with its positions in the store `store_for` makes for the settled root.
/// A root it has no store for is searched with whole positions: more memory, the same answer.
#[cfg(test)]
pub(in crate::solver) fn run_stored<M: Model, C: StateCodec<M>>(
    start: &M,
    codec_for: impl FnOnce(&M) -> Option<C>,
    budget: u64,
    hooks: Hooks,
) -> Searched {
    let (root, prefix) = match settled(start, hooks) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    run_stored_settled(&root, &prefix, codec_for, budget, hooks)
}

/// Runs a short depth-first pass of at most `dfs_budget` positions before the stored best-first
/// search, sharing `budget` and freeing the pass's visited set before best-first starts.
pub(in crate::solver) fn run_depth_first_then_stored<M: Model, C: StateCodec<M>>(
    start: &M,
    dfs_budget: u64,
    codec_for: impl FnOnce(&M) -> Option<C>,
    budget: u64,
    hooks: Hooks,
) -> Searched {
    let (root, prefix) = match settled(start, hooks) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    let probe = depth_first::search(&root, &prefix, budget.min(dfs_budget), hooks);
    match probe.outcome {
        Outcome::OutOfBudget => {}
        Outcome::Won(_) | Outcome::Exhausted(_) | Outcome::Stopped => return probe,
    }
    let remaining = budget.saturating_sub(probe.nodes);
    if remaining == 0 {
        return probe;
    }
    let mut best = run_stored_settled(&root, &prefix, codec_for, remaining, hooks);
    best.nodes += probe.nodes;
    best
}

/// Runs best-first with `codec_for(root)` (or whole positions); the root is settled and alive.
pub(in crate::solver) fn run_stored_settled<M: Model, C: StateCodec<M>>(
    root: &M,
    prefix: &[Move],
    codec_for: impl FnOnce(&M) -> Option<C>,
    budget: u64,
    hooks: Hooks,
) -> Searched {
    match codec_for(root) {
        Some(codec) => best_first::search(root, prefix, &codec, budget, hooks),
        None => best_first::search(root, prefix, &Whole, budget, hooks),
    }
}

/// Runs best-first with an open-addressed [`visited::VisitedTable`] and `codec_for(root)` (or
/// whole positions); the root is settled and alive.
pub(in crate::solver) fn run_stored_table_settled<M, C>(
    root: &M,
    prefix: &[Move],
    codec_for: impl FnOnce(&M) -> Option<C>,
    budget: u64,
    hooks: Hooks,
) -> Searched
where
    M: Model,
    M::Key: VisitedKey,
    C: StateCodec<M>,
{
    match codec_for(root) {
        Some(codec) => best_first::search_with_table(root, prefix, &codec, budget, hooks),
        None => best_first::search_with_table(root, prefix, &Whole, budget, hooks),
    }
}
