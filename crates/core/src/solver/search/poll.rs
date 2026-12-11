//! The cooperative stop: a driver asks the caller's stop signal once every
//! [`STOP_POLL_NODES`] generated positions. The next question waits for a node count, never for
//! a bit pattern of it, so a search that starts at any count (the bulk count of a depth-first
//! probe, the budget carried between Spider phases) still asks on time.

use crate::solver::STOP_POLL_NODES;

/// The stop signal of a search and the node count of its next question.
pub(super) struct Poll<'a> {
    stop: &'a dyn Fn() -> bool,
    next: u64,
}

impl<'a> Poll<'a> {
    /// A poll that asks first at the node count `from`, the count the driver starts with, so a
    /// later phase of a search asks at once.
    pub(super) fn starting_at(stop: &'a dyn Fn() -> bool, from: u64) -> Self {
        Self { stop, next: from }
    }

    /// Whether the search must stop at `nodes`; asks the signal only when its turn has come.
    #[inline]
    pub(super) fn stopped(&mut self, nodes: u64) -> bool {
        nodes >= self.next && self.ask(nodes)
    }

    #[cold]
    #[inline(never)]
    fn ask(&mut self, nodes: u64) -> bool {
        self.next = nodes.saturating_add(STOP_POLL_NODES);
        (self.stop)()
    }
}

#[cfg(test)]
#[path = "poll_tests.rs"]
mod tests;
