use super::tableau;
use crate::pile::PileSnapshot;
use crate::solver::face::{self, Face, NONE, fill, hidden_count};
use crate::solver::hash::{PositionHash, column_hash, feed_unordered};

/// `COLUMNS` tableau columns of at most `DEPTH` cards, bottom first, each with its face-down cards
/// at the bottom.
#[derive(Clone)]
pub(in crate::solver) struct Columns<const COLUMNS: usize, const DEPTH: usize> {
    cards: [[Face; DEPTH]; COLUMNS],
    len: [u8; COLUMNS],
    hidden: [u8; COLUMNS],
}

impl<const COLUMNS: usize, const DEPTH: usize> Columns<COLUMNS, DEPTH> {
    pub(in crate::solver) fn empty() -> Self {
        Self {
            cards: [[NONE; DEPTH]; COLUMNS],
            len: [0; COLUMNS],
            hidden: [0; COLUMNS],
        }
    }

    /// `None` when a column holds more than `DEPTH` cards.
    pub(in crate::solver) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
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
    pub(in crate::solver) fn len(&self, column: usize) -> usize {
        usize::from(self.len[column])
    }

    #[cfg(test)]
    pub(in crate::solver) fn lens(&self) -> [usize; COLUMNS] {
        self.len.map(usize::from)
    }

    #[inline]
    pub(in crate::solver) fn cards(&self, column: usize) -> &[Face] {
        &self.cards[column][..usize::from(self.len[column])]
    }

    #[inline]
    pub(in crate::solver) fn raw(&self, column: usize) -> &[Face; DEPTH] {
        &self.cards[column]
    }

    #[inline]
    pub(in crate::solver) fn face_up(&self, column: usize) -> &[Face] {
        &self.cards(column)[usize::from(self.hidden[column])..]
    }

    #[inline]
    pub(in crate::solver) fn hidden(&self, column: usize) -> u8 {
        self.hidden[column]
    }

    #[inline]
    pub(in crate::solver) fn is_empty(&self, column: usize) -> bool {
        self.len[column] == 0
    }

    pub(in crate::solver) fn first_empty(&self) -> Option<usize> {
        self.len.iter().position(|&len| len == 0)
    }

    pub(in crate::solver) fn empty_count(&self) -> usize {
        self.len.iter().filter(|&&len| len == 0).count()
    }

    pub(in crate::solver) fn total_cards(&self) -> usize {
        self.len.iter().map(|&len| usize::from(len)).sum()
    }

    pub(in crate::solver) fn total_hidden(&self) -> usize {
        self.hidden.iter().map(|&hidden| usize::from(hidden)).sum()
    }

    #[inline]
    pub(in crate::solver) fn top(&self, column: usize) -> Option<Face> {
        self.cards(column).last().copied()
    }

    #[inline]
    pub(in crate::solver) fn push(&mut self, column: usize, card: Face) {
        self.cards[column][usize::from(self.len[column])] = card;
        self.len[column] += 1;
    }

    /// Removes the top card of `column` and turns over the card it uncovers.
    #[inline]
    pub(in crate::solver) fn pop(&mut self, column: usize) {
        self.drop_top(column, 1);
    }

    /// Removes the top `count` cards of `column` and turns over the card they uncover.
    #[inline]
    pub(in crate::solver) fn drop_top(&mut self, column: usize, count: u8) {
        self.len[column] -= count;
        self.turn_over(column);
    }

    #[cfg(test)]
    pub(in crate::solver) fn set_hidden_for_test(&mut self, column: usize, hidden: u8) {
        self.hidden[column] = hidden;
    }

    #[cfg(test)]
    pub(in crate::solver) fn mut_card_for_test(
        &mut self,
        column: usize,
        index: usize,
    ) -> &mut Face {
        &mut self.cards[column][index]
    }

    /// Moves the top `count` cards in their order and turns over the card they uncover.
    pub(in crate::solver) fn move_top(&mut self, from: usize, to: usize, count: u8) {
        let start = self.len[from] - count;
        for at in start..self.len[from] {
            self.push(to, self.cards[from][usize::from(at)]);
        }
        self.len[from] = start;
        self.turn_over(from);
    }

    pub(in crate::solver) fn reset_with_hidden(&mut self, column: usize, hidden: u8) {
        self.hidden[column] = hidden;
        self.len[column] = hidden;
    }

    pub(in crate::solver) fn set_len(&mut self, column: usize, len: usize) -> Option<()> {
        self.len[column] = u8::try_from(len).ok()?;
        Some(())
    }

    pub(in crate::solver) fn same(&self, other: &Self) -> bool {
        self.hidden == other.hidden
            && self.len == other.len
            && (0..COLUMNS).all(|column| self.cards(column) == other.cards(column))
    }

    #[inline]
    fn turn_over(&mut self, column: usize) {
        if self.len[column] == self.hidden[column] {
            self.hidden[column] = self.hidden[column].saturating_sub(1);
        }
    }

    /// The first `active` columns in any order: two tables that differ only by their order get the
    /// same key.
    pub(in crate::solver) fn feed_active(&self, active: usize, hash: &mut PositionHash) {
        let mut hashes = [0_u64; COLUMNS];
        for (column, slot) in hashes[..active].iter_mut().enumerate() {
            *slot = column_hash(self.hidden[column], self.cards(column));
        }
        feed_unordered(hash, &mut hashes[..active]);
    }

    /// The columns in any order: two tables that differ only by their order get the same key.
    pub(in crate::solver) fn feed(&self, hash: &mut PositionHash) {
        self.feed_active(COLUMNS, hash);
    }
}
