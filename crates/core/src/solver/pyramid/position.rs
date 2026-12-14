//! The Pyramid position of the solver: which of the 28 pyramid cards remain (a bit mask), the
//! root talon in draw order with a 24-bit presence mask, the waste length, and the recycles left.

use crate::game::PyramidRules;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::face::{self, Face, rank};

pub(super) const POSITIONS: usize = 28;
const ROWS: usize = 7;
pub(super) const TALON_CAPACITY: usize = 24;
pub(super) const TARGET: u8 = 13;
const VALUE_SLOTS: usize = TARGET as usize + 1;
pub(super) const KING_VALUE: u8 = 13;
pub(super) const MAX_RELAXED_RECYCLES: u8 = 2;

/// Pyramid card presence bit mask (`0..28`).
pub(super) const MASK_BITS: u32 = POSITIONS as u32;
/// Root talon card presence bit mask (`0..24`).
pub(super) const TALON_BITS: u32 = TALON_CAPACITY as u32;
/// Waste length (`0..=24`, fits in 5 bits).
pub(super) const WASTE_BITS: u32 = 5;
/// Rule set and recycles left: `0..=2` for Relaxed, `3` for Classic.
pub(super) const MODE_BITS: u32 = 2;
/// Total payload width of the exact 64-bit position code.
pub(super) const PAYLOAD_BITS: u32 = MASK_BITS + TALON_BITS + WASTE_BITS + MODE_BITS;
/// Mode code reserved for Pyramid Classic (always 0 recycles left).
pub(super) const MODE_CLASSIC: u64 = 3;

const _: () = assert!(PAYLOAD_BITS == 59);
const _: () = assert!(TALON_CAPACITY < (1 << WASTE_BITS));
const _: () = assert!((MAX_RELAXED_RECYCLES as u64) < MODE_CLASSIC);
const _: () = assert!(MODE_CLASSIC < (1 << MODE_BITS));

const fn row_start(row: usize) -> usize {
    row * (row + 1) / 2
}

/// `(row, index)` of every pyramid position, row by row.
const fn layout() -> [(u8, u8); POSITIONS] {
    let mut places = [(0, 0); POSITIONS];
    let mut at = 0;
    let mut row = 0;
    while row < ROWS {
        let mut index = 0;
        while index <= row {
            places[at] = (row as u8, index as u8);
            at += 1;
            index += 1;
        }
        row += 1;
    }
    places
}

/// The two positions that cover each pyramid position, as a bit mask.
const fn covers() -> [u32; POSITIONS] {
    let mut table = [0u32; POSITIONS];
    let places = layout();
    let mut at = 0;
    while at < POSITIONS {
        let (row, index) = (places[at].0 as usize, places[at].1 as usize);
        if row + 1 < ROWS {
            let below = row_start(row + 1) + index;
            table[at] = (1 << below) | (1 << (below + 1));
        }
        at += 1;
    }
    table
}

pub(super) const PLACES: [(u8, u8); POSITIONS] = layout();
pub(super) const COVERS: [u32; POSITIONS] = covers();

/// A card that may leave the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Slot {
    Stock,
    Waste,
    Pyramid(u8),
}

#[derive(Clone)]
pub(in crate::solver) struct Position {
    pub(super) classic: bool,
    pub(super) values: [u8; POSITIONS],
    pub(super) mask: u32,
    talon_values: [u8; TALON_CAPACITY],
    pub(super) talon_mask: u32,
    pub(super) waste_len: u8,
    pub(super) recycles_left: u8,
}

pub(super) fn value(face: Face) -> u8 {
    rank(face) + 1
}

impl Position {
    /// Reads the snapshot of a Pyramid game. `None` when it does not look like one or does not
    /// fit the 59-bit state encoding.
    pub(in crate::solver) fn from_piles(
        rules: PyramidRules,
        piles: &[PileSnapshot],
        recycles_left: u32,
    ) -> Option<Self> {
        let classic = rules == PyramidRules::Classic;
        let max_recycles = if classic { 0 } else { MAX_RELAXED_RECYCLES };
        let recycles_left = u8::try_from(recycles_left)
            .ok()
            .filter(|&count| count <= max_recycles)?;
        let stock = face::cards_of(piles, PileRef::Stock);
        let waste = face::cards_of(piles, PileRef::Waste);
        let total = waste.len().checked_add(stock.len())?;
        if total > TALON_CAPACITY {
            return None;
        }
        let mut talon_values = [0; TALON_CAPACITY];
        let mut at = 0;
        for card in waste {
            talon_values[at] = value(face::face(card.card));
            at += 1;
        }
        for card in stock.iter().rev() {
            talon_values[at] = value(face::face(card.card));
            at += 1;
        }
        let mut position = Self {
            classic,
            values: [0; POSITIONS],
            mask: 0,
            talon_values,
            talon_mask: (1u32 << total) - 1,
            waste_len: u8::try_from(waste.len()).ok()?,
            recycles_left,
        };
        for (index, &(row, pos)) in PLACES.iter().enumerate() {
            let cards = face::cards_of(piles, PileRef::Pyramid { row, index: pos });
            if let Some(card) = cards.first() {
                position.values[index] = value(face::face(card.card));
                position.mask |= 1 << index;
            }
        }
        Some(position)
    }

    #[inline]
    pub(super) fn talon_len(&self) -> u8 {
        self.talon_mask.count_ones() as u8
    }

    #[inline]
    pub(super) fn stock_len(&self) -> u8 {
        self.talon_len().saturating_sub(self.waste_len)
    }

    /// Bit indices of `(stock_top, waste_top)` in `talon_values`, found in one pass over
    /// `talon_mask`.
    #[inline]
    pub(super) fn talon_tops(&self) -> (Option<usize>, Option<usize>) {
        let mut remaining = self.talon_mask;
        if self.waste_len == 0 {
            let stock = (remaining != 0).then_some(remaining.trailing_zeros() as usize);
            return (stock, None);
        }
        for _ in 0..(self.waste_len - 1) {
            remaining &= remaining.wrapping_sub(1);
        }
        let waste = (remaining != 0).then_some(remaining.trailing_zeros() as usize);
        remaining &= remaining.wrapping_sub(1);
        let stock = (remaining != 0).then_some(remaining.trailing_zeros() as usize);
        (stock, waste)
    }

    pub(super) fn talon_values(&self) -> impl Iterator<Item = u8> + '_ {
        let mut remaining = self.talon_mask;
        std::iter::from_fn(move || {
            if remaining == 0 {
                return None;
            }
            let bit = remaining.trailing_zeros() as usize;
            remaining &= remaining - 1;
            Some(self.talon_values[bit])
        })
    }

    #[inline]
    pub(super) fn talon_value(&self, bit: usize) -> u8 {
        self.talon_values[bit]
    }

    pub(super) fn is_free(&self, at: usize) -> bool {
        self.mask & (1 << at) != 0 && self.mask & COVERS[at] == 0
    }

    pub(super) fn can_draw(&self) -> bool {
        self.stock_len() > 0 || (self.waste_len > 0 && self.recycles_left > 0)
    }

    /// One `Move::Stock`: the stock top to the waste, or the waste back to the stock.
    pub(super) fn draw(&mut self) {
        if self.stock_len() > 0 {
            self.waste_len += 1;
            return;
        }
        if self.waste_len > 0 && self.recycles_left > 0 {
            self.waste_len = 0;
            self.recycles_left -= 1;
        }
    }

    pub(super) fn take(&mut self, slot: Slot) {
        match slot {
            Slot::Stock => {
                if let (Some(bit), _) = self.talon_tops() {
                    self.talon_mask &= !(1 << bit);
                }
            }
            Slot::Waste => {
                if let (_, Some(bit)) = self.talon_tops() {
                    self.talon_mask &= !(1 << bit);
                    self.waste_len = self.waste_len.saturating_sub(1);
                }
            }
            Slot::Pyramid(at) => self.mask &= !(1 << at),
        }
    }

    pub(super) fn is_won(&self) -> bool {
        self.mask == 0 && (!self.classic || self.talon_mask == 0)
    }

    /// True when some value on the pyramid has more cards than partners (`13 - v`) left on the
    /// table, so no sequence of removals can clear the pyramid.
    pub(super) fn is_dead(&self) -> bool {
        let mut pyramid = [0u8; VALUE_SLOTS];
        let mut table = [0u8; VALUE_SLOTS];
        for at in (0..POSITIONS).filter(|&at| self.mask & (1 << at) != 0) {
            pyramid[usize::from(self.values[at])] += 1;
            table[usize::from(self.values[at])] += 1;
        }
        for value in self.talon_values() {
            table[usize::from(value)] += 1;
        }
        (1..TARGET).any(|v| pyramid[usize::from(v)] > table[usize::from(TARGET - v)])
    }

    #[inline]
    fn mode_bits(&self) -> u64 {
        if self.classic {
            MODE_CLASSIC
        } else {
            u64::from(self.recycles_left)
        }
    }

    /// Exact 59-bit key relative to the root talon: pyramid mask, talon presence mask, waste
    /// length, and rule/recycles mode.
    #[inline]
    pub(super) fn key(&self) -> u64 {
        let mask = u64::from(self.mask);
        let talon = u64::from(self.talon_mask) << MASK_BITS;
        let waste = u64::from(self.waste_len) << (MASK_BITS + TALON_BITS);
        let mode = self.mode_bits() << (MASK_BITS + TALON_BITS + WASTE_BITS);
        mask | talon | waste | mode
    }

    #[cfg(test)]
    pub(super) fn same(&self, other: &Self) -> bool {
        self.classic == other.classic
            && self.values == other.values
            && self.mask == other.mask
            && self.talon_values == other.talon_values
            && self.talon_mask == other.talon_mask
            && self.waste_len == other.waste_len
            && self.recycles_left == other.recycles_left
    }

    #[cfg(test)]
    pub(super) fn same_state(&self, other: &Self) -> bool {
        let same_pyramid = (0..POSITIONS)
            .filter(|&at| self.mask & (1 << at) != 0)
            .all(|at| self.values[at] == other.values[at]);
        self.classic == other.classic
            && self.mask == other.mask
            && self.recycles_left == other.recycles_left
            && self.waste_len == other.waste_len
            && same_pyramid
            && self.talon_values().eq(other.talon_values())
    }
}
