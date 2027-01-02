//! Which columns are interchangeable, and what a search leaves out because of it.

use super::position::{COLUMNS, Position};
use crate::solver_models::hash::{PositionHash, column_hash, feed_unordered};

impl Position {
    /// This position for a search that takes its columns for alike and so proves nothing.
    pub(super) fn with_columns_alike(&self) -> Self {
        Self {
            columns_alike: true,
            ..self.clone()
        }
    }

    /// The leading columns that keep their place, because the stock still deals another card onto
    /// each of them; the columns after them are interchangeable.
    fn fixed_columns(&self) -> usize {
        if self.columns_alike {
            0
        } else {
            self.stock_len.min(COLUMNS)
        }
    }

    /// Whether the empty column `to` is just like an empty column before it, so that a move there
    /// gives nothing new.
    pub(super) fn repeats_an_empty_column(&self, to: usize) -> bool {
        (self.fixed_columns()..to).any(|column| self.columns.is_empty(column))
    }

    /// Whether the move only swaps two interchangeable columns: a whole column with nothing face
    /// down onto an empty one.
    pub(super) fn swaps_alike_columns(&self, from: usize, to: usize, count: usize) -> bool {
        self.columns.is_empty(to)
            && count == self.columns.len(from)
            && self.columns.hidden(from) == 0
            && from.min(to) >= self.fixed_columns()
    }

    /// Equal for positions that differ only by the order of interchangeable columns.
    pub(super) fn key(&self) -> u128 {
        let mut hash = PositionHash::new();
        let mut columns: [u64; COLUMNS] = std::array::from_fn(|column| {
            column_hash(self.columns.hidden(column), self.columns.cards(column))
        });
        let (fixed, alike) = columns.split_at_mut(self.fixed_columns());
        for &mut column in fixed {
            hash.feed(column);
        }
        feed_unordered(&mut hash, alike);
        hash.feed(u64::try_from(self.stock_len).unwrap_or(0));
        hash.feed(u64::from(self.removed));
        hash.key()
    }
}
