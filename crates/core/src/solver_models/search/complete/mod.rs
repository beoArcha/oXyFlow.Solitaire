//! Complete search drivers whose exhausted search proves a position unwinnable, together with
//! the shared root gate that settles a position and rejects provably dead roots.

mod best_first;
mod depth_first;
mod visited;

pub(in crate::solver_models) use depth_first::search_with_table as run_depth_first_table;
pub(super) use visited::search_best_first_default;
pub(in crate::solver_models) use visited::{BestFirstVisited, HashSetVisited, TableVisited};
#[cfg(test)]
pub(in crate::solver_models) use visited::{run_best_first_whole, run_stored};

use super::visited::VisitedKey;
use super::{Hooks, Model, Outcome, PrunedSearched, QuickPass, Searched, Strategy, solution};
use crate::moves::Move;

/// Proof token constructible only inside `search::complete`, so pruned drivers and plans cannot
/// build [`Outcome::Exhausted`].
pub(crate) struct Exhausted(());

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

/// Searches from `start` with at most `budget` positions generated (the first one included).
pub(in crate::solver_models) fn run<M: Model>(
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

/// Best-first search backed by [`super::visited::VisitedTable`], entering through the shared root gate.
pub(in crate::solver_models) fn run_best_first_table<M>(
    start: &M,
    budget: u64,
    hooks: Hooks,
) -> Searched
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
pub(in crate::solver_models) fn run_probe_then_best_first<M: Model, V: BestFirstVisited<M>>(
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

/// Depth-first search of the [`QuickPass::quick`] position and, only when that is exhausted without a
/// win, of `start` itself with the rest of `budget`. An exhausted quick search proves nothing, so
/// only the second one can answer [`Outcome::Exhausted`]. The visited set of the first is freed, and
/// the stop signal asked, before the second reserves its own.
pub(in crate::solver_models) fn run_quick_then_complete<M: QuickPass>(
    start: &M,
    budget: u64,
    hooks: Hooks,
) -> Searched {
    let (root, prefix) = match settled(start, hooks) {
        Ok(settled) => settled,
        Err(done) => return done,
    };
    let Some(quick) = root.quick() else {
        return root.search_depth_first(&prefix, budget, hooks);
    };
    let first = quick.search_depth_first(&prefix, budget, hooks);
    if !matches!(first.outcome, Outcome::Exhausted(_)) {
        return first;
    }
    let remaining = budget.saturating_sub(first.nodes);
    if remaining == 0 {
        return Searched {
            outcome: Outcome::OutOfBudget,
            nodes: first.nodes,
        };
    }
    if (hooks.stop)() {
        return Searched {
            outcome: Outcome::Stopped,
            nodes: first.nodes,
        };
    }
    let mut complete = root.search_depth_first(&prefix, remaining, hooks);
    complete.nodes += first.nodes;
    complete
}

/// Runs a pruned search plan from `start` after the shared settle, win and dead-root gate. Only
/// that gate can produce [`Outcome::Exhausted`]; the plan returns [`PrunedSearched`].
pub(in crate::solver_models) fn run_pruned<M: Model>(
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
