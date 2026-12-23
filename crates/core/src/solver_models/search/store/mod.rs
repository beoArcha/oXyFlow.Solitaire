//! Generic node storage for best-first, weighted best-first and beam searches: a [`StateCodec`]
//! packs positions into fixed-size codes, [`NodeArena`] keeps nodes in grow-only [`Chunks`] with
//! 16-bit step codes and depths, and [`OpenHeap`] orders open node indices by priority.

mod heap;

use heap::walk_path;
pub(in crate::solver_models::search) use heap::{Chunks, OpenHeap, Trail};

use super::{Hooks, Model, solution};
use crate::moves::Move;
use std::marker::PhantomData;

/// Encodes a model position for open/closed storage and restores it later. `None` from either side
/// means the position could not be represented, so the search gives up without claiming exhaustion.
pub(in crate::solver_models) trait StateCodec<M> {
    type Code;

    fn encode(&self, position: &M) -> Option<Self::Code>;

    fn decode(&self, code: &Self::Code) -> Option<M>;
}

pub(in crate::solver_models::search) struct Whole;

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

/// One stored search node. The root sits at index `0`, so path walks terminate at `id == 0` and
/// `step` stays a plain `u16` without `Option` padding.
pub(in crate::solver_models::search) struct Node<C> {
    code: C,
    parent: u32,
    depth: u16,
    step: u16,
}

/// Outcome of checking whether a generated child wins or overflows its stored path.
pub(in crate::solver_models::search) enum WinCheck {
    Won(Vec<Move>),
    Continue,
    PathFailed,
}

/// Chunked node arena backed by a [`StateCodec`]. `parent` is bounded by `u32::MAX` (far above any
/// solver budget) and `depth` by `u16::MAX` (65,535 steps); reaching either bound returns `None`
/// without wrapping so the caller ends as `OutOfBudget`.
pub(in crate::solver_models::search) struct NodeArena<'a, M: Model, C: StateCodec<M>> {
    codec: &'a C,
    nodes: Chunks<Node<C::Code>>,
    _model: PhantomData<fn() -> M>,
}

impl<'a, M: Model, C: StateCodec<M>> NodeArena<'a, M, C> {
    pub(in crate::solver_models::search) fn new(codec: &'a C) -> Self {
        Self {
            codec,
            nodes: Chunks::new(),
            _model: PhantomData,
        }
    }

    pub(in crate::solver_models::search) fn len(&self) -> usize {
        self.nodes.len()
    }

    pub(in crate::solver_models::search) fn push_root(&mut self, root: &M) -> Option<u32> {
        let code = self.codec.encode(root)?;
        self.push_encoded(code, 0, 0, 0)
    }

    pub(in crate::solver_models::search) fn push_encoded(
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

    pub(in crate::solver_models::search) fn push_child(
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

    pub(in crate::solver_models::search) fn restore(&self, id: u32) -> Option<(M, u16)> {
        let node = self.nodes.get(usize::try_from(id).ok()?)?;
        Some((self.codec.decode(&node.code)?, node.depth))
    }

    pub(in crate::solver_models::search) fn path(&self, id: u32) -> Option<Vec<M::Step>> {
        walk_path::<M>(id, |at| {
            self.nodes.get(at).map(|node| (node.parent, node.step))
        })
    }

    #[inline]
    pub(in crate::solver_models::search) fn check_win(
        &self,
        root: &M,
        prefix: &[Move],
        parent_id: u32,
        step: M::Step,
        child: &M,
        hooks: Hooks,
    ) -> WinCheck {
        if !(child.is_won() || child.may_finish()) {
            return WinCheck::Continue;
        }
        let Some(mut path) = self.path(parent_id) else {
            return WinCheck::PathFailed;
        };
        path.push(step);
        match solution(root, prefix, &path, child, hooks) {
            Some(moves) => WinCheck::Won(moves),
            None => WinCheck::Continue,
        }
    }
}
