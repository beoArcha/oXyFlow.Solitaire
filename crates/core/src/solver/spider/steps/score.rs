//! Scoring helpers for 1-suit complete Spider moves.

use super::super::position::{Position, RUN};
use crate::solver::face::{Face, RANKS};

const COMPLETE_RUN_SCORE: u32 = 3000;
const JOIN_BASE_SCORE: u32 = 1000;
const JOIN_CHAIN_WEIGHT: u32 = 20;
const REVEAL_BASE_SCORE: u32 = 900;
const EMPTY_COLUMN_SCORE: u32 = 80;
const PLAIN_COLUMN_SCORE: u32 = 100;

impl Position {
    /// The value of the move before the penalty for what it breaks apart.
    pub(super) fn run_base(
        &self,
        from: usize,
        to: usize,
        start: usize,
        count: usize,
        joins: bool,
    ) -> u32 {
        if joins {
            self.joined_base(to, count)
        } else {
            self.plain_base(from, to, start)
        }
    }

    /// A move onto its own suit: completing a run first, a longer join next.
    fn joined_base(&self, to: usize, count: usize) -> u32 {
        let chain = self.run_len(to) + count;
        if chain >= RUN {
            COMPLETE_RUN_SCORE
        } else {
            JOIN_BASE_SCORE + JOIN_CHAIN_WEIGHT * u32::try_from(chain).unwrap_or(0)
        }
    }

    /// A move onto another suit: the reveal first, then emptying a column, the least last.
    fn plain_base(&self, from: usize, to: usize, start: usize) -> u32 {
        let hidden = self.columns.hidden(from);
        if start == usize::from(hidden) && hidden > 0 {
            REVEAL_BASE_SCORE + u32::from(hidden)
        } else if self.columns.is_empty(to) {
            EMPTY_COLUMN_SCORE
        } else {
            PLAIN_COLUMN_SCORE
        }
    }

    /// Whether the card left behind still continues a same-suit run.
    pub(super) fn breaks_suit_run(&self, from: usize, start: usize, card: Face) -> bool {
        if start <= usize::from(self.columns.hidden(from)) {
            return false;
        }
        let beneath = self.columns.cards(from)[start - 1];
        beneath / RANKS == card / RANKS && beneath % RANKS == card % RANKS + 1
    }
}
