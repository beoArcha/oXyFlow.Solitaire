//! The forced win of Golf.

use super::Golf;
use super::moves::{columns, play};
use crate::games::finish::{NODE_BUDGET, bounded_finish_dfs};
use crate::moves::Move;

impl Golf {
    /// A depth-first search over column plays only, in the order of [`Golf::enumerate_moves`],
    /// that never turns a stock card: so it finishes what the waste top and the columns clear by
    /// themselves, and nothing that needs another card out of the stock. The search stops after
    /// [`NODE_BUDGET`] positions and then answers `None`, so a winnable position can be missed but
    /// a sequence that is returned always wins. A fresh deal is not a forced win.
    pub(super) fn finishing_moves(&self) -> Option<Vec<Move>> {
        bounded_finish_dfs(self, NODE_BUDGET, |game| {
            columns()
                .filter(|&from| game.can_play(from))
                .map(play)
                .collect()
        })
    }
}
