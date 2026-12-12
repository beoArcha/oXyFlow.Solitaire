//! Complete search drivers whose exhausted search proves a position unwinnable, together with
//! the shared root gate that settles a position and rejects provably dead roots.

mod best_first;
mod depth_first;

pub(in crate::solver) use best_first::Store;
pub(super) use best_first::{Chunks, Whole, new_open_heap, push_open};
pub(in crate::solver) use depth_first::search_with_table as run_depth_first_table;

use super::{
    Finisher, Model, Outcome, PrunedSearched, Searched, Strategy, path_to, poll, solution,
    step_buf, visited,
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
fn settled<M: Model>(start: &M, finish: Finisher) -> Result<(M, Vec<Move>), Searched> {
    let mut root = start.clone();
    let mut prefix = Vec::new();
    root.settle(&mut prefix);
    if let Some(moves) = solution(&root, &prefix, &[], &root, finish) {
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
    finish: Finisher,
) -> Searched {
    depth_first::search(root, prefix, budget, finish)
}

/// Default best-first driver for [`Model::search_best_first`]; the root is settled and alive.
pub(super) fn search_best_first_default<M: Model>(
    root: &M,
    prefix: &[Move],
    budget: u64,
    finish: Finisher,
) -> Searched {
    best_first::search(root, prefix, &Whole, budget, finish)
}

/// Searches from `start` with at most `budget` positions generated (the first one included).
pub(in crate::solver) fn run<M: Model>(
    strategy: Strategy,
    start: &M,
    budget: u64,
    finish: Finisher,
) -> Searched {
    let (root, prefix) = match settled(start, finish) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    match strategy {
        Strategy::DepthFirst => root.search_depth_first(&prefix, budget, finish),
        Strategy::BestFirst => root.search_best_first(&prefix, budget, finish),
    }
}

/// Runs a pruned search plan from `start` after the shared settle, win and dead-root gate. Only
/// that gate can produce [`Outcome::Exhausted`]; the plan returns [`PrunedSearched`].
pub(in crate::solver) fn run_pruned<M: Model>(
    start: &M,
    budget: u64,
    finish: Finisher,
    plan: impl FnOnce(&M, &[Move], u64, Finisher) -> PrunedSearched,
) -> Searched {
    let (root, prefix) = match settled(start, finish) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    if budget <= 1 {
        return Searched {
            outcome: Outcome::OutOfBudget,
            nodes: budget.min(1),
        };
    }
    plan(&root, &prefix, budget, finish).into_searched()
}

/// The best-first search keeping whole positions, for tests that compare a packed store against
/// the unpacked baseline.
#[cfg(test)]
pub(in crate::solver) fn run_best_first_whole<M: Model>(
    start: &M,
    budget: u64,
    finish: Finisher,
) -> Searched {
    let (root, prefix) = match settled(start, finish) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    best_first::search(&root, &prefix, &Whole, budget, finish)
}

/// The best-first search with its positions in the store `store_for` makes for the settled root.
/// A root it has no store for is searched with whole positions: more memory, the same answer.
#[cfg(test)]
pub(in crate::solver) fn run_stored<M: Model, S: Store<M>>(
    start: &M,
    store_for: impl FnOnce(&M) -> Option<S>,
    budget: u64,
    finish: Finisher,
) -> Searched {
    let (root, prefix) = match settled(start, finish) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    run_stored_settled(&root, &prefix, store_for, budget, finish)
}

/// Runs a short depth-first pass of at most `dfs_budget` positions before the stored best-first
/// search, sharing `budget` and freeing the pass's visited set before best-first starts.
pub(in crate::solver) fn run_depth_first_then_stored<M: Model, S: Store<M>>(
    start: &M,
    dfs_budget: u64,
    store_for: impl FnOnce(&M) -> Option<S>,
    budget: u64,
    finish: Finisher,
) -> Searched {
    let (root, prefix) = match settled(start, finish) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    let probe = depth_first::search(&root, &prefix, budget.min(dfs_budget), finish);
    match probe.outcome {
        Outcome::OutOfBudget => {}
        Outcome::Won(_) | Outcome::Exhausted(_) | Outcome::Stopped => return probe,
    }
    let remaining = budget.saturating_sub(probe.nodes);
    if remaining == 0 {
        return probe;
    }
    let mut best = run_stored_settled(&root, &prefix, store_for, remaining, finish);
    best.nodes += probe.nodes;
    best
}

/// Runs best-first with `store_for(root)` (or whole positions); the root is settled and alive.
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
