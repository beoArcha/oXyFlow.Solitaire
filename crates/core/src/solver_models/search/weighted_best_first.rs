//! Weighted best-first search: the open position with the lowest `g_weight * depth + score` is
//! expanded next, the newest first among equals. Every generated position stays in memory, so the
//! limit bounds the memory too. The steps come from [`Model::ranked_steps`], which may leave some
//! out, so giving up is always `OutOfBudget`, never `Exhausted`.

use super::poll::Poll;
use super::step_buf::StepBuf;
use super::store::{NodeArena, OpenHeap, StateCodec, Whole, WinCheck};
use super::{Hooks, Model, PrunedOutcome, PrunedSearched};
use crate::moves::Move;
use crate::solver_models::hash::{Seen, seen_with_budget};

/// How much one level of depth weighs against the model's estimate, and how many steps of a
/// position are tried.
#[derive(Clone, Copy)]
pub(in crate::solver_models) struct WeightedConfig {
    pub(in crate::solver_models) g_weight: u32,
    pub(in crate::solver_models) children: usize,
}

fn end(outcome: PrunedOutcome, nodes: u64) -> PrunedSearched {
    PrunedSearched { outcome, nodes }
}

/// Searches from `root` (settled and alive) with `used` positions already spent and `limit` as the
/// total, encoding generated positions with `codec` (or keeping whole positions when `None`).
pub(in crate::solver_models) fn search<M: Model, C: StateCodec<M>>(
    root: &M,
    prefix: &[Move],
    codec: Option<&C>,
    used: u64,
    limit: u64,
    config: WeightedConfig,
    hooks: Hooks,
) -> PrunedSearched {
    match codec {
        Some(codec) => search_stored(root, prefix, codec, used, limit, config, hooks),
        None => search_stored(root, prefix, &Whole, used, limit, config, hooks),
    }
}

struct WeightedSearch<'a, M: Model, C: StateCodec<M>> {
    root: &'a M,
    prefix: &'a [Move],
    used: u64,
    limit: u64,
    config: WeightedConfig,
    hooks: Hooks<'a>,
    seen: Seen<M::Key>,
    arena: NodeArena<'a, M, C>,
    open: OpenHeap,
    poll: Poll<'a>,
}

impl<'a, M: Model, C: StateCodec<M>> WeightedSearch<'a, M, C> {
    #[inline(always)]
    fn expand_step(
        &mut self,
        parent: &M,
        id: u32,
        parent_depth: u16,
        step: M::Step,
    ) -> Option<PrunedSearched> {
        if self.poll.stopped() {
            return Some(end(PrunedOutcome::Stopped, self.used));
        }
        let mut child = parent.clone();
        child.apply(step);
        if child.is_dead() || !self.seen.insert(child.key()) {
            return None;
        }
        if self.used >= self.limit {
            return Some(end(PrunedOutcome::OutOfBudget, self.used));
        }
        self.used += 1;
        match self
            .arena
            .check_win(self.root, self.prefix, id, step, &child, self.hooks)
        {
            WinCheck::Won(moves) => return Some(end(PrunedOutcome::Won(moves), self.used)),
            WinCheck::PathFailed => return Some(end(PrunedOutcome::OutOfBudget, self.used)),
            WinCheck::Continue => {}
        }
        let Some((child_id, child_depth)) = self.arena.push_child(&child, id, step, parent_depth)
        else {
            return Some(end(PrunedOutcome::OutOfBudget, self.used));
        };
        let priority = u32::from(child_depth)
            .saturating_mul(self.config.g_weight)
            .saturating_add(child.score());
        self.open.push(priority, child_id);
        None
    }
}

fn search_stored<M: Model, C: StateCodec<M>>(
    root: &M,
    prefix: &[Move],
    codec: &C,
    used: u64,
    limit: u64,
    config: WeightedConfig,
    hooks: Hooks,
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
    let mut state = WeightedSearch {
        root,
        prefix,
        used,
        limit,
        config,
        hooks,
        seen,
        arena,
        open,
        poll: Poll::new(hooks.stop),
    };
    let mut candidates = StepBuf::new();
    while let Some(id) = state.open.pop() {
        let Some((parent, parent_depth)) = state.arena.restore(id) else {
            return end(PrunedOutcome::OutOfBudget, state.used);
        };
        parent.ranked_steps(config.children, &mut candidates);
        for step in candidates.iter() {
            if let Some(done) = state.expand_step(&parent, id, parent_depth, step) {
                return done;
            }
        }
    }
    end(PrunedOutcome::OutOfBudget, state.used)
}
