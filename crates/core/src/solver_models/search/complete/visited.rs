use super::super::store::{StateCodec, Whole};
use super::super::visited::VisitedKey;
use super::super::{Hooks, Model, Searched};
use super::best_first;
#[cfg(test)]
use super::settled;
use crate::moves::Move;

/// Visited-set backing chosen by a recipe for best-first search, letting each model supply only
/// its state codec without hardcoding `HashSet` or [`super::super::visited::VisitedTable`].
pub(in crate::solver_models) trait BestFirstVisited<M: Model> {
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
pub(in crate::solver_models) struct HashSetVisited;

/// Flat open-addressed [`super::super::visited::VisitedTable`] for high-budget best-first searches.
pub(in crate::solver_models) struct TableVisited;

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
pub(in crate::solver_models::search) fn search_best_first_default<
    M: Model,
    V: BestFirstVisited<M>,
>(
    root: &M,
    prefix: &[Move],
    budget: u64,
    visited: V,
    hooks: Hooks,
) -> Searched {
    visited.search(root, prefix, |_| Option::<Whole>::None, budget, hooks)
}

/// The best-first search keeping whole positions, for tests that compare a packed store against
/// the unpacked baseline.
#[cfg(test)]
pub(in crate::solver_models) fn run_best_first_whole<M: Model>(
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
pub(in crate::solver_models) fn run_stored<M: Model, C: StateCodec<M>>(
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

/// Runs best-first with `codec_for(root)` (or whole positions); the root is settled and alive.
fn run_stored_settled<M: Model, C: StateCodec<M>>(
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

/// Runs best-first with an open-addressed [`super::super::visited::VisitedTable`] and
/// `codec_for(root)` (or whole positions); the root is settled and alive.
fn run_stored_table_settled<M, C>(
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
