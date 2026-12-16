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
    /// `None` when a column holds more than `DEPTH` cards.
    pub(in crate::solver) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        const { assert!(DEPTH <= u8::MAX as usize) };
        let mut columns = Self {
            cards: [[NONE; DEPTH]; COLUMNS],
            len: [0; COLUMNS],
            hidden: [0; COLUMNS],
        };
        for column in 0..COLUMNS {
            let cards = face::cards_of(piles, tableau(column));
            columns.len[column] = fill(&mut columns.cards[column], cards)?;
            columns.hidden[column] = hidden_count(cards)?;
        }
        Some(columns)
    }

    pub(in crate::solver) fn cards(&self, column: usize) -> &[Face] {
        &self.cards[column][..usize::from(self.len[column])]
    }

    pub(in crate::solver) fn face_up(&self, column: usize) -> &[Face] {
        &self.cards(column)[usize::from(self.hidden[column])..]
    }

    pub(in crate::solver) fn hidden(&self, column: usize) -> u8 {
        self.hidden[column]
    }

    pub(in crate::solver) fn is_empty(&self, column: usize) -> bool {
        self.len[column] == 0
    }

    pub(in crate::solver) fn top(&self, column: usize) -> Option<Face> {
        self.cards(column).last().copied()
    }

    pub(in crate::solver) fn push(&mut self, column: usize, card: Face) {
        self.cards[column][usize::from(self.len[column])] = card;
        self.len[column] += 1;
    }

    /// Removes the top card of `column` and turns over the card it uncovers.
    pub(in crate::solver) fn pop(&mut self, column: usize) {
        self.len[column] -= 1;
        self.turn_over(column);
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

    pub(in crate::solver) fn same(&self, other: &Self) -> bool {
        self.hidden == other.hidden
            && self.len == other.len
            && (0..COLUMNS).all(|column| self.cards(column) == other.cards(column))
    }

    fn turn_over(&mut self, column: usize) {
        if self.len[column] == self.hidden[column] {
            self.hidden[column] = self.hidden[column].saturating_sub(1);
        }
    }

    /// The columns in any order: two tables that differ only by their order get the same key.
    pub(in crate::solver) fn feed(&self, hash: &mut PositionHash) {
        let mut hashes: [u64; COLUMNS] =
            std::array::from_fn(|column| column_hash(self.hidden[column], self.cards(column)));
        feed_unordered(hash, &mut hashes);
    }
}
