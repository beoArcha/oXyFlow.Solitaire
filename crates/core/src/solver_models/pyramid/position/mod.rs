//! The Pyramid position of the solver: which of the 28 pyramid cards remain (a bit mask), the
//! root talon in draw order with a 24-bit presence mask, the waste length, and the recycles left.

mod table;
mod talon;

use crate::pile::PileSnapshot;
use crate::variant::PyramidRules;

pub(super) use table::{COVERS, PLACES, POSITIONS, ROWS, TALON_CAPACITY, row_start};

pub(super) const TARGET: u8 = 13;
pub(super) const VALUE_SLOTS: usize = TARGET as usize + 1;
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

/// A card that may leave the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Slot {
    Stock,
    Waste,
    Pyramid(u8),
}

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    pub(super) classic: bool,
    pub(super) values: [u8; POSITIONS],
    pub(super) mask: u32,
    talon_values: [u8; TALON_CAPACITY],
    pub(super) talon_mask: u32,
    pub(super) waste_len: u8,
    pub(super) recycles_left: u8,
}

impl Position {
    /// Reads the snapshot of a Pyramid game. `None` when it does not look like one or does not
    /// fit the 59-bit state encoding.
    pub(in crate::solver_models) fn from_piles(
        rules: PyramidRules,
        piles: &[PileSnapshot],
        recycles_left: u32,
    ) -> Option<Self> {
        let classic = rules == PyramidRules::Classic;
        let max_recycles = if classic { 0 } else { MAX_RELAXED_RECYCLES };
        let recycles_left = u8::try_from(recycles_left)
            .ok()
            .filter(|&count| count <= max_recycles)?;
        let (talon_values, talon_mask, waste_len) = table::read_talon(piles)?;
        let (values, mask) = table::read_pyramid(piles);
        Some(Self {
            classic,
            values,
            mask,
            talon_values,
            talon_mask,
            waste_len,
            recycles_left,
        })
    }

    pub(super) fn is_free(&self, at: usize) -> bool {
        self.mask & (1 << at) != 0 && self.mask & COVERS[at] == 0
    }

    pub(super) fn is_won(&self) -> bool {
        self.mask == 0 && (!self.classic || self.talon_mask == 0)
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
