//! Exact 64-bit state codec for Pyramid (59 bits, relative to the root talon).
//!
//! | Field | Bits | Value |
//! |---|---|---|
//! | pyramid mask | 28 | bit `i`: pyramid card `i` is still on the table |
//! | talon mask | 24 | bit `i`: card `i` of the root talon is still in stock or waste |
//! | waste length | 5 | cards currently in the waste (`0..=talon_mask.count_ones()`) |
//! | rule and passes | 2 | 0..=2: Relaxed with that many recycles left; 3: Classic (0 recycles) |
//!
//! The stored code is identical to [`Position::key`] and adds no check bits, so each best-first
//! node stays 16 bytes (8-byte `u64` code plus parent, depth and step code).

#[cfg(test)]
mod tests;

use super::position::{
    MASK_BITS, MODE_BITS, MODE_CLASSIC, PAYLOAD_BITS, Position, TALON_BITS, WASTE_BITS,
};
use crate::solver_models::search::StateCodec;

pub(super) type Code = u64;

const MASK_LIMIT: u64 = (1 << MASK_BITS) - 1;
const TALON_LIMIT: u64 = (1 << TALON_BITS) - 1;
const WASTE_LIMIT: u64 = (1 << WASTE_BITS) - 1;
const MODE_LIMIT: u64 = (1 << MODE_BITS) - 1;
const TALON_SHIFT: u32 = MASK_BITS;
const WASTE_SHIFT: u32 = TALON_SHIFT + TALON_BITS;
const MODE_SHIFT: u32 = WASTE_SHIFT + WASTE_BITS;

/// The root whose pyramid card values and talon order every stored 64-bit code refers to.
pub(super) struct Layout {
    root: Position,
}

impl Layout {
    /// Builds the codec for a search rooted at `root`, verifying that `root` round-trips cleanly.
    pub(super) fn of(root: &Position) -> Option<Self> {
        let layout = Self { root: root.clone() };
        let restored = layout.decode(layout.encode(root)?)?;
        (restored.key() == root.key()).then_some(layout)
    }

    pub(super) fn encode(&self, position: &Position) -> Option<Code> {
        let valid = position.classic == self.root.classic
            && position.mask & !self.root.mask == 0
            && position.talon_mask & !self.root.talon_mask == 0
            && position.waste_len <= position.talon_len()
            && position.recycles_left <= self.root.recycles_left;
        valid.then(|| position.key())
    }

    pub(super) fn decode(&self, code: Code) -> Option<Position> {
        if code >> PAYLOAD_BITS != 0 {
            return None;
        }
        let mask = (code & MASK_LIMIT) as u32;
        let talon_mask = ((code >> TALON_SHIFT) & TALON_LIMIT) as u32;
        let waste_len = ((code >> WASTE_SHIFT) & WASTE_LIMIT) as u8;
        let mode = (code >> MODE_SHIFT) & MODE_LIMIT;
        let recycles_left = self.decode_recycles(mode)?;
        let valid = mask & !self.root.mask == 0
            && talon_mask & !self.root.talon_mask == 0
            && waste_len <= talon_mask.count_ones() as u8;
        if !valid {
            return None;
        }
        let mut position = self.root.clone();
        position.mask = mask;
        position.talon_mask = talon_mask;
        position.waste_len = waste_len;
        position.recycles_left = recycles_left;
        Some(position)
    }

    fn decode_recycles(&self, mode: u64) -> Option<u8> {
        if self.root.classic {
            return (mode == MODE_CLASSIC).then_some(0);
        }
        if mode == MODE_CLASSIC {
            return None;
        }
        let recycles = u8::try_from(mode).ok()?;
        (recycles <= self.root.recycles_left).then_some(recycles)
    }
}

impl StateCodec<Position> for Layout {
    type Code = Code;

    #[inline]
    fn encode(&self, position: &Position) -> Option<Code> {
        Layout::encode(self, position)
    }

    #[inline]
    fn decode(&self, code: &Code) -> Option<Position> {
        Layout::decode(self, *code)
    }
}
