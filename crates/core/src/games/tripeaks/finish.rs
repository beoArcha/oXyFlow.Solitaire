//! The forced win of TriPeaks.

use super::TriPeaks;
use super::moves::{play, positions};
use crate::games::finish::{NODE_BUDGET, bounded_finish_dfs};
use crate::moves::Move;

impl TriPeaks {
    /// A depth-first search over peak plays only, in the order of [`TriPeaks::enumerate_moves`],
    /// that never turns a stock card. Stops after [`NODE_BUDGET`] positions and returns `None`.
    pub(super) fn finishing_moves(&self) -> Option<Vec<Move>> {
        bounded_finish_dfs(self, NODE_BUDGET, |game| {
            positions()
                .filter(|&from| game.can_play(from))
                .map(play)
                .collect()
        })
    }
}
