//! The cooperative stop: a driver asks the caller's stop signal at its first candidate child and
//! then once every [`STOP_POLL_NODES`] candidate children it examines. A candidate counts whether
//! it becomes a node or not (a duplicate, a dead position), so a stretch of expansions that adds
//! no node still asks on time. The count is the poll's own, never a bit pattern of the node count,
//! so a driver that starts at any node count (after the depth-first probe of Klondike, between the
//! Spider phases) asks on time too.

/// How many candidate positions a search examines between two questions to the stop signal of
/// [`solve_stoppable`](crate::solver::solve_stoppable). Every candidate counts, also a duplicate or
/// dead one that adds no node, so a search that is told to stop ends within this many more
/// candidates, a few milliseconds in a release build for every variant.
pub const STOP_POLL_NODES: u64 = 1024;

/// The stop signal of a search and the candidates left until its next question.
pub(super) struct Poll<'a> {
    stop: &'a dyn Fn() -> bool,
    left: u64,
}

impl<'a> Poll<'a> {
    pub(super) fn new(stop: &'a dyn Fn() -> bool) -> Self {
        Self { stop, left: 1 }
    }

    /// Counts one examined candidate child; whether the search must stop, asking the signal only
    /// when its turn has come.
    #[inline]
    pub(super) fn stopped(&mut self) -> bool {
        self.left -= 1;
        self.left == 0 && self.ask()
    }

    #[cold]
    #[inline(never)]
    fn ask(&mut self) -> bool {
        self.left = STOP_POLL_NODES;
        (self.stop)()
    }
}

#[cfg(test)]
#[path = "poll_tests.rs"]
mod tests;
