//! Generic node storage for best-first, weighted best-first and beam searches: a [`StateCodec`]
//! packs positions into fixed-size codes, [`NodeArena`] keeps nodes in grow-only [`Chunks`] with
//! 16-bit step codes and depths, and [`OpenHeap`] orders open node indices by priority.

use super::Model;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::marker::PhantomData;

/// Encodes a model position for open/closed storage and restores it later. `None` from either side
/// means the position could not be represented, so the search gives up without claiming exhaustion.
pub(in crate::solver) trait StateCodec<M> {
    type Code;

    fn encode(&self, position: &M) -> Option<Self::Code>;

    fn decode(&self, code: &Self::Code) -> Option<M>;
}

/// Trivial codec that keeps whole cloned positions.
pub(in crate::solver::search) struct Whole;

impl<M: Clone> StateCodec<M> for Whole {
    type Code = M;

    #[inline]
    fn encode(&self, position: &M) -> Option<M> {
        Some(position.clone())
    }

    #[inline]
    fn decode(&self, code: &M) -> Option<M> {
        Some(code.clone())
    }
}

const CHUNK: usize = 4096;

/// Initial open-heap capacity (32 KiB): avoids a large OS allocation and first-touch page-fault
/// cost on short searches; once filled, the heap reserves the full budget in one step so it never
/// doubles with an old+new copy at its peak.
const INITIAL_HEAP_CAPACITY: usize = 4096;

/// A list that only grows, in chunks: a `Vec` holds the old and the new copy while it grows.
pub(super) struct Chunks<T> {
    chunks: Vec<Vec<T>>,
    len: usize,
}

impl<T> Chunks<T> {
    pub(super) fn new() -> Self {
        Self {
            chunks: Vec::new(),
            len: 0,
        }
    }

    pub(super) fn len(&self) -> usize {
        self.len
    }

    pub(super) fn push(&mut self, value: T) {
        if self.len.is_multiple_of(CHUNK) {
            self.chunks.push(Vec::with_capacity(CHUNK));
        }
        if let Some(last) = self.chunks.last_mut() {
            last.push(value);
            self.len += 1;
        }
    }

    pub(super) fn get(&self, at: usize) -> Option<&T> {
        self.chunks.get(at / CHUNK)?.get(at % CHUNK)
    }
}

/// One stored search node. The root sits at index `0`, so path walks terminate at `id == 0` and
/// `step` stays a plain `u16` without `Option` padding.
pub(super) struct Node<C> {
    code: C,
    parent: u32,
    depth: u16,
    step: u16,
}

/// Chunked node arena backed by a [`StateCodec`]. `parent` is bounded by `u32::MAX` (far above any
/// solver budget) and `depth` by `u16::MAX` (65,535 steps); reaching either bound returns `None`
/// without wrapping so the caller ends as `OutOfBudget`.
pub(super) struct NodeArena<'a, M: Model, C: StateCodec<M>> {
    codec: &'a C,
    nodes: Chunks<Node<C::Code>>,
    _model: PhantomData<fn() -> M>,
}

impl<'a, M: Model, C: StateCodec<M>> NodeArena<'a, M, C> {
    pub(super) fn new(codec: &'a C) -> Self {
        Self {
            codec,
            nodes: Chunks::new(),
            _model: PhantomData,
        }
    }

    pub(super) fn len(&self) -> usize {
        self.nodes.len()
    }

    pub(super) fn push_root(&mut self, root: &M) -> Option<u32> {
        let code = self.codec.encode(root)?;
        self.push_encoded(code, 0, 0, 0)
    }

    pub(super) fn push_encoded(
        &mut self,
        code: C::Code,
        parent: u32,
        step: u16,
        depth: u16,
    ) -> Option<u32> {
        let id = u32::try_from(self.nodes.len()).ok()?;
        self.nodes.push(Node {
            code,
            parent,
            depth,
            step,
        });
        Some(id)
    }

    pub(super) fn push_child(
        &mut self,
        position: &M,
        parent: u32,
        step: M::Step,
        parent_depth: u16,
    ) -> Option<(u32, u16)> {
        let depth = parent_depth.checked_add(1)?;
        let step = M::pack_step(step)?;
        let code = self.codec.encode(position)?;
        let id = self.push_encoded(code, parent, step, depth)?;
        Some((id, depth))
    }

    pub(super) fn restore(&self, id: u32) -> Option<(M, u16)> {
        let node = self.nodes.get(usize::try_from(id).ok()?)?;
        Some((self.codec.decode(&node.code)?, node.depth))
    }

    pub(super) fn path(&self, id: u32) -> Option<Vec<M::Step>> {
        walk_path::<M>(id, |at| {
            self.nodes.get(at).map(|node| (node.parent, node.step))
        })
    }
}

/// Steps from the root (index `0`) to `id`, read backwards through `link(at) = (parent, step)`.
fn walk_path<M: Model>(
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
/// root at index `0` follow [`NodeArena`].
pub(super) struct Trail {
    links: Chunks<(u32, u16)>,
}

impl Trail {
    pub(super) fn new() -> Self {
        let mut links = Chunks::new();
        links.push((0, 0));
        Self { links }
    }

    pub(super) fn push(&mut self, parent: u32, step: u16) -> Option<u32> {
        let id = u32::try_from(self.links.len()).ok()?;
        self.links.push((parent, step));
        Some(id)
    }

    pub(super) fn path<M: Model>(&self, id: u32) -> Option<Vec<M::Step>> {
        walk_path::<M>(id, |at| self.links.get(at).copied())
    }
}

/// Priority queue of open node indices, lowest priority first and newest index first among equals.
pub(super) struct OpenHeap {
    heap: BinaryHeap<Reverse<(u32, Reverse<u32>)>>,
    max_capacity: usize,
}

impl OpenHeap {
    pub(super) fn new(max_capacity: usize) -> Self {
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
    pub(super) fn push(&mut self, priority: u32, id: u32) {
        if self.heap.len() == self.heap.capacity() && self.heap.capacity() < self.max_capacity {
            self.grow();
        }
        self.heap.push(Reverse((priority, Reverse(id))));
    }

    #[inline]
    pub(super) fn pop(&mut self) -> Option<u32> {
        self.heap.pop().map(|Reverse((_, Reverse(id)))| id)
    }
}
