//! Weighted best-first search: the open position with the lowest `g_weight * depth + score` is
//! expanded next, the newest first among equals. Every generated position stays in memory, so the
//! limit bounds the memory too. The steps come from [`Model::ranked_steps`], which may leave some
//! out, so giving up is always `OutOfBudget`, never `Exhausted`.

use super::poll::Poll;
use super::step_buf::StepBuf;
use super::store::{NodeArena, OpenHeap, StateCodec, Whole};
use super::{Finisher, Model, PrunedOutcome, PrunedSearched, solution};
use crate::moves::Move;
use crate::solver::hash::seen_with_budget;

/// How much one level of depth weighs against the model's estimate, and how many steps of a
/// position are tried.
#[derive(Clone, Copy)]
pub(in crate::solver) struct WeightedConfig {
    pub(in crate::solver) g_weight: u32,
    pub(in crate::solver) children: usize,
}

fn end(outcome: PrunedOutcome, nodes: u64) -> PrunedSearched {
    PrunedSearched { outcome, nodes }
}

/// Searches from `root` (settled and alive) with `used` positions already spent and `limit` as the
/// total, encoding generated positions with `codec` (or keeping whole positions when `None`).
pub(in crate::solver) fn search<M: Model, C: StateCodec<M>>(
    root: &M,
    prefix: &[Move],
    codec: Option<&C>,
    used: u64,
    limit: u64,
    config: WeightedConfig,
    finish: Finisher,
) -> PrunedSearched {
    match codec {
        Some(codec) => search_stored(root, prefix, codec, used, limit, config, finish),
        None => search_stored(root, prefix, &Whole, used, limit, config, finish),
    }
}

fn search_stored<M: Model, C: StateCodec<M>>(
    root: &M,
    prefix: &[Move],
    codec: &C,
    mut used: u64,
    limit: u64,
    config: WeightedConfig,
    finish: Finisher,
) -> PrunedSearched {
    let remaining = limit.saturating_sub(used);
    let mut seen = seen_with_budget(remaining);
    seen.insert(root.key());
    let mut arena = NodeArena::new(codec);
    let mut open = OpenHeap::new(usize::try_from(remaining.max(1)).unwrap_or(0));
    let Some(root_id) = arena.push_root(root) else {
        return end(PrunedOutcome::OutOfBudget, used);
    };
    open.push(root.score(), root_id);
    let mut candidates = StepBuf::new();
    let mut poll = Poll::new(finish.stop);
    while let Some(id) = open.pop() {
        let Some((parent, parent_depth)) = arena.restore(id) else {
            return end(PrunedOutcome::OutOfBudget, used);
        };
        parent.ranked_steps(config.children, &mut candidates);
        for step in candidates.iter() {
            if poll.stopped() {
                return end(PrunedOutcome::Stopped, used);
            }
            let mut child = parent.clone();
            child.apply(step);
            if child.is_dead() || !seen.insert(child.key()) {
                continue;
            }
            if used >= limit {
                return end(PrunedOutcome::OutOfBudget, used);
            }
            used += 1;
            if child.is_won() || child.may_finish() {
                let Some(mut path) = arena.path(id) else {
                    return end(PrunedOutcome::OutOfBudget, used);
                };
                path.push(step);
                if let Some(moves) = solution(root, prefix, &path, &child, finish) {
                    return end(PrunedOutcome::Won(moves), used);
                }
            }
            let Some((child_id, child_depth)) = arena.push_child(&child, id, step, parent_depth)
            else {
                return end(PrunedOutcome::OutOfBudget, used);
            };
            let priority = u32::from(child_depth)
                .saturating_mul(config.g_weight)
                .saturating_add(child.score());
            open.push(priority, child_id);
        }
    }
    end(PrunedOutcome::OutOfBudget, used)
}
