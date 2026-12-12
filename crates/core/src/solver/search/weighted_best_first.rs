//! Weighted best-first search: the open position with the lowest `g_weight * depth + score` is
//! expanded next, the newest first among equals. Every generated position stays in memory, so the
//! limit bounds the memory too. The steps come from [`Model::ranked_steps`], which may leave some
//! out, so giving up is always `OutOfBudget`, never `Exhausted`.

use super::complete::{Chunks, Store, Whole, new_open_heap, push_open};
use super::poll::Poll;
use super::step_buf::StepBuf;
use super::{Finisher, Model, PrunedOutcome, PrunedSearched, path_to, solution};
use crate::moves::Move;
use crate::solver::hash::seen_with_budget;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// How much one level of depth weighs against the model's estimate, and how many steps of a
/// position are tried.
#[derive(Clone, Copy)]
pub(in crate::solver) struct WeightedConfig {
    pub(in crate::solver) g_weight: u32,
    pub(in crate::solver) children: usize,
}

struct Node<K, S> {
    kept: K,
    parent: u32,
    step: Option<S>,
    depth: u32,
}

struct Tree<'a, M: Model, S: Store<M>> {
    store: &'a S,
    nodes: Chunks<Node<S::Kept, M::Step>>,
    open: BinaryHeap<Reverse<(u32, Reverse<u32>)>>,
    max_open: usize,
    g_weight: u32,
}

impl<M: Model, S: Store<M>> Tree<'_, M, S> {
    fn add(&mut self, position: M, parent: u32, step: Option<M::Step>, depth: u32) -> Option<()> {
        let id = u32::try_from(self.nodes.len()).ok()?;
        let priority = depth
            .saturating_mul(self.g_weight)
            .saturating_add(position.score());
        self.nodes.push(Node {
            kept: self.store.keep(position)?,
            parent,
            step,
            depth,
        });
        push_open(
            &mut self.open,
            self.max_open,
            Reverse((priority, Reverse(id))),
        );
        Some(())
    }

    fn restore(&self, id: u32) -> Option<(M, u32)> {
        let node = self.nodes.get(usize::try_from(id).ok()?)?;
        Some((self.store.restore(&node.kept)?, node.depth))
    }

    fn path(&self, id: u32) -> Vec<M::Step> {
        path_to(usize::try_from(id).unwrap_or(usize::MAX), |at| {
            let node = self.nodes.get(at)?;
            Some((usize::try_from(node.parent).ok()?, node.step))
        })
    }
}

/// Searches from `root` (settled and alive) with `used` positions already spent and `limit` as the
/// total, keeping generated positions in `store` (or whole positions when `store` is `None`).
pub(in crate::solver) fn search<M: Model, S: Store<M>>(
    root: &M,
    prefix: &[Move],
    store: Option<&S>,
    used: u64,
    limit: u64,
    config: WeightedConfig,
    finish: Finisher,
) -> PrunedSearched {
    match store {
        Some(store) => search_stored(root, prefix, store, used, limit, config, finish),
        None => search_stored(root, prefix, &Whole, used, limit, config, finish),
    }
}

fn search_stored<M: Model, S: Store<M>>(
    root: &M,
    prefix: &[Move],
    store: &S,
    used: u64,
    limit: u64,
    config: WeightedConfig,
    finish: Finisher,
) -> PrunedSearched {
    let mut used = used;
    let remaining = limit.saturating_sub(used);
    let mut seen = seen_with_budget(remaining);
    seen.insert(root.key());
    let max_open = usize::try_from(remaining.max(1)).unwrap_or(0);
    let mut tree = Tree {
        store,
        nodes: Chunks::new(),
        open: new_open_heap(max_open),
        max_open,
        g_weight: config.g_weight,
    };
    if tree.add(root.clone(), 0, None, 0).is_none() {
        return PrunedSearched {
            outcome: PrunedOutcome::OutOfBudget,
            nodes: used,
        };
    }
    let mut sink = Vec::new();
    let mut candidates = StepBuf::new();
    let mut poll = Poll::new(finish.stop);
    while let Some(Reverse((_, Reverse(id)))) = tree.open.pop() {
        let Some((parent, parent_depth)) = tree.restore(id) else {
            return PrunedSearched {
                outcome: PrunedOutcome::OutOfBudget,
                nodes: used,
            };
        };
        parent.ranked_steps(config.children, &mut candidates);
        for step in candidates.iter() {
            if poll.stopped() {
                return PrunedSearched {
                    outcome: PrunedOutcome::Stopped,
                    nodes: used,
                };
            }
            let mut child = parent.clone();
            sink.clear();
            child.apply(step, &mut sink);
            if child.is_dead() || !seen.insert(child.key()) {
                continue;
            }
            if used >= limit {
                return PrunedSearched {
                    outcome: PrunedOutcome::OutOfBudget,
                    nodes: used,
                };
            }
            used += 1;
            if child.is_won() || child.may_finish() {
                let mut path = tree.path(id);
                path.push(step);
                if let Some(moves) = solution(root, prefix, &path, &child, finish) {
                    return PrunedSearched {
                        outcome: PrunedOutcome::Won(moves),
                        nodes: used,
                    };
                }
            }
            let child_depth = parent_depth.saturating_add(1);
            if tree.add(child, id, Some(step), child_depth).is_none() {
                return PrunedSearched {
                    outcome: PrunedOutcome::OutOfBudget,
                    nodes: used,
                };
            }
        }
    }
    PrunedSearched {
        outcome: PrunedOutcome::OutOfBudget,
        nodes: used,
    }
}
