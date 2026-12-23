//! The Scorpion-family position of the solver: seven or ten tableau columns with their face-down
//! counts, up to three stock cards (Scorpion and Wasp), up to two reserve cards (Three Blind Mice)
//! and the bitmask of suits whose complete king-to-ace runs have already been collected.

mod parse;

use crate::rules::EmptyColumn;
use crate::solver_models::board::{Columns, SUITS};
use crate::solver_models::face::{Face, KING, RANKS, rank};
use crate::solver_models::hash::{PositionHash, column_hash, feed_unordered};
use crate::variant::{SINGLE_DECK_SIZE, ScorpionRules};

pub(super) const MAX_COLUMNS: usize = 10;
pub(super) const CLASSIC_COLUMNS: usize = 7;
/// A column can hold the whole deck.
pub(super) const COLUMN_CAPACITY: usize = SINGLE_DECK_SIZE as usize;
pub(super) const MAX_STOCK: usize = 3;
pub(super) const MAX_RESERVES: usize = 2;
pub(super) const RUN_LEN: usize = RANKS as usize;
pub(super) const ALL_SUITS_MASK: u8 = (1 << SUITS) - 1;

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    pub(super) rules: ScorpionRules,
    pub(super) active_columns: usize,
    pub(super) columns: Columns<MAX_COLUMNS, COLUMN_CAPACITY>,
    pub(super) stock: [Face; MAX_STOCK],
    pub(super) stock_len: u8,
    pub(super) reserves: [Face; MAX_RESERVES],
    pub(super) reserve_count: usize,
    pub(super) collected_mask: u8,
}

impl Position {
    pub(super) const fn rules(&self) -> ScorpionRules {
        self.rules
    }

    pub(super) const fn empty_column(&self) -> EmptyColumn {
        self.rules.empty_column()
    }

    /// Leading columns that receive a specific stock card when the stock is dealt and are
    /// therefore not interchangeable with the remaining columns.
    pub(super) fn fixed_columns(&self) -> usize {
        usize::from(self.stock_len).min(self.active_columns)
    }

    pub(super) fn is_won(&self) -> bool {
        self.collected_mask == ALL_SUITS_MASK
    }

    pub(super) fn collected_count(&self) -> u32 {
        self.collected_mask.count_ones()
    }

    pub(super) fn empty_accepts(&self, card: Face) -> bool {
        match self.rules.empty_column() {
            EmptyColumn::KingOnly => rank(card) == KING,
            EmptyColumn::Any => true,
        }
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        let stock_len = usize::from(self.stock_len);
        self.rules == other.rules
            && self.active_columns == other.active_columns
            && self.columns.same(&other.columns)
            && self.stock_len == other.stock_len
            && self.stock[..stock_len] == other.stock[..stock_len]
            && self.reserve_count == other.reserve_count
            && self.reserves[..self.reserve_count] == other.reserves[..other.reserve_count]
            && self.collected_mask == other.collected_mask
    }

    /// Canonical key: symmetric columns (all columns once the stock is empty, or columns beyond
    /// the stock targets while the stock holds cards) and the two reserve cells are order-free.
    pub(super) fn key(&self) -> u128 {
        let mut hash = PositionHash::new();
        let fixed = self.fixed_columns();
        for column in 0..fixed {
            hash.feed(column_hash(
                self.columns.hidden(column),
                self.columns.cards(column),
            ));
        }
        let mut sym = [0_u64; MAX_COLUMNS];
        let sym_count = self.active_columns - fixed;
        for (slot, column) in sym[..sym_count].iter_mut().zip(fixed..self.active_columns) {
            *slot = column_hash(self.columns.hidden(column), self.columns.cards(column));
        }
        feed_unordered(&mut hash, &mut sym[..sym_count]);
        feed_stock_and_reserves(self, &mut hash);
        hash.feed(u64::from(self.collected_mask));
        hash.key()
    }
}

fn feed_stock_and_reserves(position: &Position, hash: &mut PositionHash) {
    hash.feed(u64::from(position.stock_len));
    for &card in &position.stock[..usize::from(position.stock_len)] {
        hash.feed(u64::from(card));
    }
    if position.reserve_count == MAX_RESERVES {
        let (first, second) = (position.reserves[0], position.reserves[1]);
        hash.feed(u64::from(first.min(second)));
        hash.feed(u64::from(first.max(second)));
    }
}
