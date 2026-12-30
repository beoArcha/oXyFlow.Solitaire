//! Compact position of Nestor.
//!
//! # Why 28 bits suffice
//!
//! Nestor has no stock, no building, and no refilling of empty places: cards are never added,
//! reordered, or moved between piles. Each of the eight columns only ever pops its top card, so
//! its remaining cards are always the prefix `columns[col][0..heights[col]]` of the root deal
//! (with `heights[col]` in `0..=6`, 3 bits per column = 24 bits). Each of the four reserve slots
//! only ever transitions from occupied to empty (`free_mask`, 4 bits). Together these 28 bits
//! uniquely and losslessly determine the full board state relative to the root deal inside a
//! single `u32`. Which reserve cards are open follows from `free_mask` and the option
//! `nestor_reserve_row`, which has a bit of its own above them, so a key of one option value is
//! never a key of the other.
//!
//! # Why canonical `min_first` pair ordering is not used
//!
//! Unlike Classic Monte Carlo between two gap closings, removing a column top in Nestor uncovers
//! the card beneath it (as does removing the open card of a reserve row). A later pair `(c, d)` with `c > a` can uncover a card that must then pair
//! with an earlier place `a < c` (verified by an explicit counterexample in `dead_tests.rs`). The
//! model therefore searches all legal pairs without a `min_first` restriction and relies on the
//! exact visited key, buried-card closure dead test, safe-pair settling, and
//! taller-column-first move ordering.

use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::face::{NONE, cards_of};

pub(super) const COLUMNS: usize = 8;
pub(super) const COLUMN_HEIGHT: usize = 6;
pub(super) const FREE_CARDS: usize = 4;
pub(super) const PLACES: usize = COLUMNS + FREE_CARDS;
pub(super) const HEIGHT_BITS: u32 = 3;
pub(super) const KEY_BITS: u32 = COLUMNS as u32 * HEIGHT_BITS + FREE_CARDS as u32;
pub(super) const RESERVE_ROW_BIT: u32 = KEY_BITS;
pub(super) const RANKS: usize = 13;

const _: () = {
    assert!(COLUMN_HEIGHT < (1 << HEIGHT_BITS));
    assert!(KEY_BITS == 28);
    assert!(RESERVE_ROW_BIT < u32::BITS);
};

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    pub(super) reserve_row: bool,
    pub(super) columns: [[u8; COLUMN_HEIGHT]; COLUMNS],
    pub(super) heights: [u8; COLUMNS],
    pub(super) free: [u8; FREE_CARDS],
    pub(super) free_mask: u8,
}

fn read_columns(piles: &[PileSnapshot]) -> Option<([[u8; COLUMN_HEIGHT]; COLUMNS], [u8; COLUMNS])> {
    let mut columns = [[NONE; COLUMN_HEIGHT]; COLUMNS];
    let mut heights = [0u8; COLUMNS];
    for col in 0..COLUMNS {
        let cards = cards_of(piles, PileRef::Tableau(u8::try_from(col).ok()?));
        if cards.len() > COLUMN_HEIGHT {
            return None;
        }
        for (slot, tc) in columns[col].iter_mut().zip(cards) {
            *slot = tc.card.rank.index();
        }
        heights[col] = u8::try_from(cards.len()).ok()?;
    }
    Some((columns, heights))
}

fn read_free(piles: &[PileSnapshot]) -> Option<([u8; FREE_CARDS], u8)> {
    let mut free = [NONE; FREE_CARDS];
    let mut free_mask = 0u8;
    for (slot, entry) in free.iter_mut().enumerate() {
        let cards = cards_of(piles, PileRef::Cell(u8::try_from(slot).ok()?));
        if cards.len() > 1 {
            return None;
        }
        if let Some(tc) = cards.first() {
            *entry = tc.card.rank.index();
            free_mask |= 1u8 << slot;
        }
    }
    Some((free, free_mask))
}

impl Position {
    /// Reads a Nestor snapshot of a game with default options.
    #[cfg(test)]
    pub(in crate::solver_models) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        Self::from_piles_with(false, piles)
    }

    /// Reads a Nestor snapshot, with only the last reserve card open when `reserve_row`. Returns `None` if any column exceeds `COLUMN_HEIGHT` cards or any
    /// reserve slot holds more than one card.
    pub(in crate::solver_models) fn from_piles_with(
        reserve_row: bool,
        piles: &[PileSnapshot],
    ) -> Option<Self> {
        let (columns, heights) = read_columns(piles)?;
        let (free, free_mask) = read_free(piles)?;
        Some(Self {
            reserve_row,
            columns,
            heights,
            free,
            free_mask,
        })
    }

    #[inline]
    pub(super) fn is_won(&self) -> bool {
        self.free_mask == 0 && self.heights == [0; COLUMNS]
    }

    /// The open slots of the reserve while `occupied` are the slots that still hold a card: all of
    /// them, or only the last one of a reserve row.
    #[inline]
    pub(super) fn open_reserve(&self, occupied: u8) -> u8 {
        if self.reserve_row && occupied != 0 {
            1 << occupied.ilog2()
        } else {
            occupied
        }
    }

    #[inline]
    pub(super) fn top_rank(&self, place: u8) -> Option<u8> {
        let index = usize::from(place);
        if index < COLUMNS {
            let h = usize::from(self.heights[index]);
            (h > 0).then(|| self.columns[index][h - 1])
        } else {
            let slot = index - COLUMNS;
            let open = self.open_reserve(self.free_mask);
            (slot < FREE_CARDS && open & (1u8 << slot) != 0).then(|| self.free[slot])
        }
    }

    #[inline]
    pub(super) fn place_height(&self, place: u8) -> u32 {
        let index = usize::from(place);
        if index < COLUMNS {
            u32::from(self.heights[index])
        } else {
            0
        }
    }

    #[inline]
    pub(super) fn take_place(&mut self, place: u8) {
        let index = usize::from(place);
        if index < COLUMNS {
            self.heights[index] = self.heights[index].saturating_sub(1);
        } else {
            let slot = index - COLUMNS;
            if slot < FREE_CARDS {
                self.free_mask &= !(1u8 << slot);
            }
        }
    }

    #[inline]
    pub(super) fn cards_left(&self) -> u32 {
        let cols: u32 = self.heights.iter().map(|&h| u32::from(h)).sum();
        cols + self.free_mask.count_ones()
    }

    /// Exact 29-bit key relative to the root deal: 8 column heights (3 bits each) + 4 reserve bits,
    /// with the option `nestor_reserve_row` in the bit above.
    #[inline]
    pub(super) fn key(&self) -> u32 {
        let mut packed = 0u32;
        for &h in &self.heights {
            packed = (packed << HEIGHT_BITS) | u32::from(h);
        }
        let option = u32::from(self.reserve_row) << RESERVE_ROW_BIT;
        option | (packed << FREE_CARDS) | u32::from(self.free_mask)
    }

    #[cfg(test)]
    pub(super) fn same_exact(&self, other: &Self) -> bool {
        self.reserve_row == other.reserve_row
            && self.columns == other.columns
            && self.heights == other.heights
            && self.free == other.free
            && self.free_mask == other.free_mask
    }

    #[cfg(test)]
    pub(super) fn same_state(&self, other: &Self) -> bool {
        if self.key() != other.key() {
            return false;
        }
        let cols_match = (0..COLUMNS).all(|c| {
            let h = usize::from(self.heights[c]);
            self.columns[c][..h] == other.columns[c][..h]
        });
        let free_match = (0..FREE_CARDS)
            .filter(|&s| self.free_mask & (1u8 << s) != 0)
            .all(|s| self.free[s] == other.free[s]);
        cols_match && free_match
    }
}
