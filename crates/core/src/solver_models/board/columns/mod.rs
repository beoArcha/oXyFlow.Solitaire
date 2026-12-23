mod moves;

use super::tableau;
use crate::pile::PileSnapshot;
use crate::solver_models::face::{self, Face, NONE, fill, hidden_count};
use crate::solver_models::hash::{PositionHash, column_hash, feed_unordered};

/// `COLUMNS` tableau columns of at most `DEPTH` cards, bottom first, each with its face-down cards
/// at the bottom.
#[derive(Clone)]
pub(in crate::solver_models) struct Columns<const COLUMNS: usize, const DEPTH: usize> {
    cards: [[Face; DEPTH]; COLUMNS],
    len: [u8; COLUMNS],
    hidden: [u8; COLUMNS],
}

impl<const COLUMNS: usize, const DEPTH: usize> Columns<COLUMNS, DEPTH> {
    pub(in crate::solver_models) fn empty() -> Self {
        Self {
            cards: [[NONE; DEPTH]; COLUMNS],
            len: [0; COLUMNS],
            hidden: [0; COLUMNS],
        }
    }

    /// `None` when a column holds more than `DEPTH` cards.
    pub(in crate::solver_models) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        const { assert!(DEPTH <= u8::MAX as usize) };
        let mut columns = Self::empty();
        for column in 0..COLUMNS {
            let cards = face::cards_of(piles, tableau(column));
            columns.len[column] = fill(&mut columns.cards[column], cards)?;
            columns.hidden[column] = hidden_count(cards)?;
        }
        Some(columns)
    }

    #[inline]
    pub(in crate::solver_models) fn len(&self, column: usize) -> usize {
        usize::from(self.len[column])
    }

    #[cfg(test)]
    pub(in crate::solver_models) fn lens(&self) -> [usize; COLUMNS] {
        self.len.map(usize::from)
    }

    #[inline]
    pub(in crate::solver_models) fn cards(&self, column: usize) -> &[Face] {
        &self.cards[column][..usize::from(self.len[column])]
    }

    #[inline]
    pub(in crate::solver_models) fn raw(&self, column: usize) -> &[Face; DEPTH] {
        &self.cards[column]
    }

    #[inline]
    pub(in crate::solver_models) fn face_up(&self, column: usize) -> &[Face] {
        &self.cards(column)[usize::from(self.hidden[column])..]
    }

    #[inline]
    pub(in crate::solver_models) fn hidden(&self, column: usize) -> u8 {
        self.hidden[column]
    }

    #[inline]
    pub(in crate::solver_models) fn is_empty(&self, column: usize) -> bool {
        self.len[column] == 0
    }

    pub(in crate::solver_models) fn first_empty(&self) -> Option<usize> {
        self.len.iter().position(|&len| len == 0)
    }

    pub(in crate::solver_models) fn empty_count(&self) -> usize {
        self.len.iter().filter(|&&len| len == 0).count()
    }

    pub(in crate::solver_models) fn total_cards(&self) -> usize {
        self.len.iter().map(|&len| usize::from(len)).sum()
    }

    pub(in crate::solver_models) fn total_hidden(&self) -> usize {
        self.hidden.iter().map(|&hidden| usize::from(hidden)).sum()
    }

    #[inline]
    pub(in crate::solver_models) fn top(&self, column: usize) -> Option<Face> {
        self.cards(column).last().copied()
    }

    /// Number of cards above the first occurrence of `target` across the first `active` columns.
    #[inline]
    pub(in crate::solver_models) fn cards_above(
        &self,
        active: usize,
        target: Face,
    ) -> Option<usize> {
        (0..active).find_map(|column| {
            let cards = self.cards(column);
            cards
                .iter()
                .position(|&card| card == target)
                .map(|at| cards.len() - 1 - at)
        })
    }

    pub(in crate::solver_models) fn same(&self, other: &Self) -> bool {
        self.hidden == other.hidden
            && self.len == other.len
            && (0..COLUMNS).all(|column| self.cards(column) == other.cards(column))
    }

    /// The first `active` columns in any order: two tables that differ only by their order get the
    /// same key.
    pub(in crate::solver_models) fn feed_active(&self, active: usize, hash: &mut PositionHash) {
        let mut hashes = [0_u64; COLUMNS];
        for (column, slot) in hashes[..active].iter_mut().enumerate() {
            *slot = column_hash(self.hidden[column], self.cards(column));
        }
        feed_unordered(hash, &mut hashes[..active]);
    }

    /// Feeds the columns in any order: two tables that differ only by the order of their columns
    /// get the same key, so the search visits such a position once.
    pub(in crate::solver_models) fn feed(&self, hash: &mut PositionHash) {
        self.feed_active(COLUMNS, hash);
    }
}
