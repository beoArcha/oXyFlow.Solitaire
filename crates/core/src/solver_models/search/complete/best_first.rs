//! Best-first search: the open position with the lowest [`Model::score`], plus
//! [`Model::STEP_PENALTY`] for every step taken, is expanded next, the newest first among equals.
//! Every generated position stays in memory, so the budget also bounds the memory.

use super::super::poll::Poll;
use super::super::step_buf::StepBuf;
use super::super::store::{NodeArena, OpenHeap, StateCodec, WinCheck};
use super::super::visited::{VisitedKey, VisitedSet, VisitedTable};
use super::super::{Hooks, Model, Outcome, Searched};
use super::exhausted;
use crate::moves::Move;
use crate::solver_models::hash::seen_with_budget;

fn finish<M: Model, C: StateCodec<M>>(arena: &NodeArena<'_, M, C>, outcome: Outcome) -> Searched {
    Searched {
        outcome,
        nodes: arena.len() as u64,
    }
}

/// Best-first search with a reserved `HashSet` and positions encoded by `codec`; the root is
/// settled and alive.
pub(super) fn search<M: Model, C: StateCodec<M>>(
    root: &M,
    prefix: &[Move],
    codec: &C,
    budget: u64,
    hooks: Hooks,
) -> Searched {
    search_with(root, prefix, codec, budget, seen_with_budget(budget), hooks).0
}

/// Best-first search with an open-addressed [`VisitedTable`] and positions encoded by `codec`; the
/// root is settled and alive.
pub(super) fn search_with_table<M, C>(
    root: &M,
    prefix: &[Move],
    codec: &C,
    budget: u64,
    hooks: Hooks,
) -> Searched
where
    M: Model,
    M::Key: VisitedKey,
    C: StateCodec<M>,
{
    let seen = VisitedTable::with_budget(budget);
    let initial_capacity = seen.capacity();
    let (searched, seen) = search_with(root, prefix, codec, budget, seen, hooks);
    debug_assert_eq!(seen.capacity(), initial_capacity);
    searched
}

struct Search<'a, M: Model, C: StateCodec<M>, V> {
    root: &'a M,
    prefix: &'a [Move],
    budget: u64,
    hooks: Hooks<'a>,
    seen: V,
    arena: NodeArena<'a, M, C>,
    open: OpenHeap,
    poll: Poll<'a>,
}

impl<'a, M: Model, C: StateCodec<M>, V: VisitedSet<M::Key>> Search<'a, M, C, V> {
    #[inline(always)]
    fn expand_step(&mut self, parent: &M, id: u32, depth: u16, step: M::Step) -> Option<Searched> {
        if self.poll.stopped() {
            return Some(finish(&self.arena, Outcome::Stopped));
        }
        let mut child = parent.clone();
        child.apply(step);
        if child.is_dead() || !self.seen.insert(child.key()) {
            return None;
        }
        if self.arena.len() as u64 >= self.budget {
            return Some(finish(&self.arena, Outcome::OutOfBudget));
        }
        match self
            .arena
            .check_win(self.root, self.prefix, id, step, &child, self.hooks)
        {
            WinCheck::Won(moves) => {
                return Some(Searched {
                    outcome: Outcome::Won(moves),
                    nodes: self.arena.len() as u64 + 1,
                });
            }
            WinCheck::PathFailed => return Some(finish(&self.arena, Outcome::OutOfBudget)),
            WinCheck::Continue => {}
        }
        let Some((child_id, child_depth)) = self.arena.push_child(&child, id, step, depth) else {
            return Some(finish(&self.arena, Outcome::OutOfBudget));
        };
        let priority = M::STEP_PENALTY
            .saturating_mul(u32::from(child_depth))
            .saturating_add(child.score());
        self.open.push(priority, child_id);
        None
    }
}

fn search_with<M: Model, C: StateCodec<M>, V: VisitedSet<M::Key>>(
    root: &M,
    prefix: &[Move],
    codec: &C,
    budget: u64,
    mut seen: V,
    hooks: Hooks,
) -> (Searched, V) {
    seen.insert(root.key());
    let mut arena = NodeArena::new(codec);
    let mut open = OpenHeap::new(usize::try_from(budget.max(1)).unwrap_or(0));
    let Some(root_id) = arena.push_root(root) else {
        return (finish(&arena, Outcome::OutOfBudget), seen);
    };
    open.push(root.score(), root_id);
    let mut state = Search {
        root,
        prefix,
        budget,
        hooks,
        seen,
        arena,
        open,
        poll: Poll::new(hooks.stop),
    };
    let mut steps = StepBuf::new();
    while let Some(id) = state.open.pop() {
        steps.clear();
        let Some((parent, depth)) = state.arena.restore(id) else {
            return (finish(&state.arena, Outcome::OutOfBudget), state.seen);
        };
        parent.steps(&mut steps);
        for step in steps.iter() {
            if let Some(done) = state.expand_step(&parent, id, depth, step) {
                return (done, state.seen);
            }
        }
    }
    let done = finish(&state.arena, exhausted());
    (done, state.seen)
}
