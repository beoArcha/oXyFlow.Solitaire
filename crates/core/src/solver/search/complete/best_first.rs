//! Best-first search: the open position with the lowest [`Model::score`], plus
//! [`Model::STEP_PENALTY`] for every step taken, is expanded next, the newest first among equals.
//! Every generated position stays in memory, so the budget also bounds the memory.

use super::poll::Poll;
use super::step_buf::StepBuf;
use super::{Finisher, Model, Outcome, Searched, exhausted, path_to, solution};
use crate::moves::Move;
use crate::solver::hash::seen_with_budget;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// How the search keeps a position until it is expanded. `None` from either side means that the
/// position is lost, so the search can no longer prove anything and gives up.
pub(in crate::solver) trait Store<M> {
    type Kept;

    fn keep(&self, position: M) -> Option<Self::Kept>;

    fn restore(&self, kept: &Self::Kept) -> Option<M>;
}

pub(in crate::solver::search) struct Whole;

impl<M: Clone> Store<M> for Whole {
    type Kept = M;

    fn keep(&self, position: M) -> Option<M> {
        Some(position)
    }

    fn restore(&self, kept: &M) -> Option<M> {
        Some(kept.clone())
    }
}

struct Node<K, S> {
    kept: K,
    parent: u32,
    step: Option<S>,
    depth: u32,
}

const CHUNK: usize = 4096;

/// Initial open-heap capacity (32 KiB): avoids a large OS allocation and first-touch page-fault
/// cost on short searches; once filled, the heap reserves the full budget in one step so it never
/// doubles with an old+new copy at its peak.
pub(super) const INITIAL_HEAP_CAPACITY: usize = 4096;

pub(in crate::solver::search) fn new_open_heap(
    max_capacity: usize,
) -> BinaryHeap<Reverse<(u32, Reverse<u32>)>> {
    BinaryHeap::with_capacity(max_capacity.min(INITIAL_HEAP_CAPACITY))
}

#[cold]
#[inline(never)]
fn grow_open_heap(open: &mut BinaryHeap<Reverse<(u32, Reverse<u32>)>>, max_capacity: usize) {
    open.reserve_exact(max_capacity - open.len());
}

#[inline]
pub(in crate::solver::search) fn push_open(
    open: &mut BinaryHeap<Reverse<(u32, Reverse<u32>)>>,
    max_capacity: usize,
    entry: Reverse<(u32, Reverse<u32>)>,
) {
    if open.len() == open.capacity() && open.capacity() < max_capacity {
        grow_open_heap(open, max_capacity);
    }
    open.push(entry);
}

/// A list that only grows, in chunks: a `Vec` holds the old and the new copy while it grows.
pub(in crate::solver::search) struct Chunks<T> {
    chunks: Vec<Vec<T>>,
    len: usize,
}

impl<T> Chunks<T> {
    pub(in crate::solver::search) fn new() -> Self {
        Self {
            chunks: Vec::new(),
            len: 0,
        }
    }

    pub(in crate::solver::search) fn len(&self) -> usize {
        self.len
    }

    pub(in crate::solver::search) fn push(&mut self, value: T) {
        if self.len.is_multiple_of(CHUNK) {
            self.chunks.push(Vec::with_capacity(CHUNK));
        }
        if let Some(last) = self.chunks.last_mut() {
            last.push(value);
            self.len += 1;
        }
    }

    pub(in crate::solver::search) fn get(&self, at: usize) -> Option<&T> {
        self.chunks.get(at / CHUNK)?.get(at % CHUNK)
    }
}

struct Tree<'a, M: Model, S: Store<M>> {
    store: &'a S,
    nodes: Chunks<Node<S::Kept, M::Step>>,
    open: BinaryHeap<Reverse<(u32, Reverse<u32>)>>,
    max_open: usize,
}

impl<M: Model, S: Store<M>> Tree<'_, M, S> {
    fn add(&mut self, position: M, parent: u32, step: Option<M::Step>, depth: u32) -> Option<()> {
        let id = u32::try_from(self.nodes.len).ok()?;
        let priority = M::STEP_PENALTY
            .saturating_mul(depth)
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

    fn end(&self, outcome: Outcome) -> Searched {
        Searched {
            outcome,
            nodes: self.nodes.len as u64,
        }
    }
}

/// Best-first search with positions kept in `store`; the root is settled and alive.
pub(super) fn search<M: Model, S: Store<M>>(
    root: &M,
    prefix: &[Move],
    store: &S,
    budget: u64,
    finish: Finisher,
) -> Searched {
    let mut seen = seen_with_budget(budget);
    seen.insert(root.key());
    let max_open = usize::try_from(budget.max(1)).unwrap_or(0);
    let mut tree = Tree {
        store,
        nodes: Chunks {
            chunks: Vec::new(),
            len: 0,
        },
        open: new_open_heap(max_open),
        max_open,
    };
    if tree.add(root.clone(), 0, None, 0).is_none() {
        return tree.end(Outcome::OutOfBudget);
    }
    let mut sink = Vec::new();
    let mut steps = StepBuf::new();
    let mut poll = Poll::new(finish.stop);
    while let Some(Reverse((_, Reverse(id)))) = tree.open.pop() {
        steps.clear();
        let Some((parent, depth)) = tree.restore(id) else {
            return tree.end(Outcome::OutOfBudget);
        };
        parent.steps(&mut steps);
        for step in steps.iter() {
            if poll.stopped() {
                return tree.end(Outcome::Stopped);
            }
            let mut child = parent.clone();
            sink.clear();
            child.apply(step, &mut sink);
            if child.is_dead() || !seen.insert(child.key()) {
                continue;
            }
            if tree.nodes.len as u64 >= budget {
                return tree.end(Outcome::OutOfBudget);
            }
            if child.is_won() || child.may_finish() {
                let mut path = tree.path(id);
                path.push(step);
                if let Some(moves) = solution(root, prefix, &path, &child, finish) {
                    return Searched {
                        outcome: Outcome::Won(moves),
                        nodes: tree.nodes.len as u64 + 1,
                    };
                }
            }
            let child_depth = depth.saturating_add(1);
            if tree.add(child, id, Some(step), child_depth).is_none() {
                return tree.end(Outcome::OutOfBudget);
            }
        }
    }
    tree.end(exhausted())
}
