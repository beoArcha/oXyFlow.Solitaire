use super::super::Model;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const CHUNK: usize = 4096;

/// Initial open-heap capacity (32 KiB): avoids a large OS allocation and first-touch page-fault
/// cost on short searches; once filled, the heap reserves the full budget in one step so it never
/// doubles with an old+new copy at its peak.
const INITIAL_HEAP_CAPACITY: usize = 4096;

/// A list that only grows, in chunks: a `Vec` holds the old and the new copy while it grows.
pub(in crate::solver_models::search) struct Chunks<T> {
    chunks: Vec<Vec<T>>,
    len: usize,
}

impl<T> Chunks<T> {
    pub(in crate::solver_models::search) fn new() -> Self {
        Self {
            chunks: Vec::new(),
            len: 0,
        }
    }

    pub(in crate::solver_models::search) fn len(&self) -> usize {
        self.len
    }

    pub(in crate::solver_models::search) fn push(&mut self, value: T) {
        if self.len.is_multiple_of(CHUNK) {
            self.chunks.push(Vec::with_capacity(CHUNK));
        }
        if let Some(last) = self.chunks.last_mut() {
            last.push(value);
            self.len += 1;
        }
    }

    pub(in crate::solver_models::search) fn get(&self, at: usize) -> Option<&T> {
        self.chunks.get(at / CHUNK)?.get(at % CHUNK)
    }
}

/// Steps from the root (index `0`) to `id`, read backwards through `link(at) = (parent, step)`.
pub(super) fn walk_path<M: Model>(
    id: u32,
    link: impl Fn(usize) -> Option<(u32, u16)>,
) -> Option<Vec<M::Step>> {
    let mut steps = Vec::new();
    let mut at = id;
    while at != 0 {
        let (parent, step) = link(usize::try_from(at).ok()?)?;
        if parent >= at {
            return None;
        }
        steps.push(M::unpack_step(step)?);
        at = parent;
    }
    steps.reverse();
    Some(steps)
}

/// Back links of a search that never restores a past position, such as a beam search, which keeps
/// codes only for its live level: 8 bytes per node instead of a whole stored node. Bounds and the
/// root at index `0` follow [`super::NodeArena`].
pub(in crate::solver_models::search) struct Trail {
    links: Chunks<(u32, u16)>,
}

impl Trail {
    pub(in crate::solver_models::search) fn new() -> Self {
        let mut links = Chunks::new();
        links.push((0, 0));
        Self { links }
    }

    pub(in crate::solver_models::search) fn push(&mut self, parent: u32, step: u16) -> Option<u32> {
        let id = u32::try_from(self.links.len()).ok()?;
        self.links.push((parent, step));
        Some(id)
    }

    pub(in crate::solver_models::search) fn path<M: Model>(&self, id: u32) -> Option<Vec<M::Step>> {
        walk_path::<M>(id, |at| self.links.get(at).copied())
    }
}

/// Priority queue of open node indices, lowest priority first and newest index first among equals.
pub(in crate::solver_models::search) struct OpenHeap {
    heap: BinaryHeap<Reverse<(u32, Reverse<u32>)>>,
    max_capacity: usize,
}

impl OpenHeap {
    pub(in crate::solver_models::search) fn new(max_capacity: usize) -> Self {
        Self {
            heap: BinaryHeap::with_capacity(max_capacity.min(INITIAL_HEAP_CAPACITY)),
            max_capacity,
        }
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self) {
        self.heap.reserve_exact(self.max_capacity - self.heap.len());
    }

    #[inline]
    pub(in crate::solver_models::search) fn push(&mut self, priority: u32, id: u32) {
        if self.heap.len() == self.heap.capacity() && self.heap.capacity() < self.max_capacity {
            self.grow();
        }
        self.heap.push(Reverse((priority, Reverse(id))));
    }

    #[inline]
    pub(in crate::solver_models::search) fn pop(&mut self) -> Option<u32> {
        self.heap.pop().map(|Reverse((_, Reverse(id)))| id)
    }
}
