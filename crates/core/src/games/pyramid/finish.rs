//! The forced win of Pyramid.

use super::Pyramid;
use crate::games::finish::{NODE_BUDGET, bounded_finish_dfs};
use crate::moves::Move;

impl Pyramid {
    /// A depth-first search over removals only, in the order of [`Pyramid::enumerate_moves`], that
    /// never draws or recycles: so it finishes what the stock top, the waste top and the pyramid
    /// can clear by themselves, and nothing that needs another card out of the stock. The search
    /// stops after [`NODE_BUDGET`] positions and then answers `None`, so a winnable position can be
    /// missed but a sequence that is returned always wins. A fresh deal is not a forced win.
    pub(super) fn finishing_moves(&self) -> Option<Vec<Move>> {
        bounded_finish_dfs(self, NODE_BUDGET, |game| {
            game.enumerate_moves()
                .into_iter()
                .filter(|&mv| mv != Move::Stock)
                .collect()
        })
    }
}
