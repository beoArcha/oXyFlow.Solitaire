//! Best-first search: the open position with the lowest [`Model::score`], plus
//! [`Model::STEP_PENALTY`] for every step taken, is expanded next, the newest first among equals.
//! Every generated position stays in memory, so the budget also bounds the memory.

use super::poll::Poll;
use super::step_buf::StepBuf;
use super::store::{NodeArena, OpenHeap, StateCodec};
use super::visited::{VisitedKey, VisitedSet, VisitedTable};
use super::{Hooks, Model, Outcome, Searched, exhausted, solution};
use crate::moves::Move;
use crate::solver::hash::seen_with_budget;

fn end<M: Model, C: StateCodec<M>>(arena: &NodeArena<'_, M, C>, outcome: Outcome) -> Searched {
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
        return (end(&arena, Outcome::OutOfBudget), seen);
    };
    open.push(root.score(), root_id);
    let mut steps = StepBuf::new();
    let mut poll = Poll::new(hooks.stop);
    while let Some(id) = open.pop() {
        steps.clear();
        let Some((parent, depth)) = arena.restore(id) else {
            return (end(&arena, Outcome::OutOfBudget), seen);
        };
        parent.steps(&mut steps);
        for step in steps.iter() {
            if poll.stopped() {
                return (end(&arena, Outcome::Stopped), seen);
            }
            let mut child = parent.clone();
            child.apply(step);
            if child.is_dead() || !seen.insert(child.key()) {
                continue;
            }
            if arena.len() as u64 >= budget {
                return (end(&arena, Outcome::OutOfBudget), seen);
            }
            if child.is_won() || child.may_finish() {
                let Some(mut path) = arena.path(id) else {
                    return (end(&arena, Outcome::OutOfBudget), seen);
                };
                path.push(step);
                if let Some(moves) = solution(root, prefix, &path, &child, hooks) {
                    return (
                        Searched {
                            outcome: Outcome::Won(moves),
                            nodes: arena.len() as u64 + 1,
                        },
                        seen,
                    );
                }
            }
            let Some((child_id, child_depth)) = arena.push_child(&child, id, step, depth) else {
                return (end(&arena, Outcome::OutOfBudget), seen);
            };
            let priority = M::STEP_PENALTY
                .saturating_mul(u32::from(child_depth))
                .saturating_add(child.score());
            open.push(priority, child_id);
        }
    }
    (end(&arena, exhausted()), seen)
}
