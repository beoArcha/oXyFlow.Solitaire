//! Packed Scorpion-family positions in 128 bits (`[u64; 2]`), relative to the root of the search.
//!
//! | Layout | Variant | Fields (bits) | Payload | Check |
//! |---|---|---|---|---|
//! | `ClassicLayout` | Scorpion | suits 4, stock 1, columns 28, stock_below 18, parents 48 | 99 | 29 |
//! | `WaspLayout` | Wasp | suits 4, stock 1, columns 42, stock_below 18, parents 48 | 113 | 15 |
//! | `MiceLayout` | Three Blind Mice | suits 4, reserves 2, columns 40, parents 48 | 94 | 34 |

mod columns;
mod decode;
mod encode;
mod links;
mod root;
#[cfg(test)]
mod tests;

use super::position::{CLASSIC_COLUMNS, MAX_COLUMNS, MAX_RESERVES, MAX_STOCK, Position};
use crate::solver_models::board::SUITS;
use crate::solver_models::face::{Face, KING, RANKS, rank, suit};
use crate::solver_models::packed::Packed;
use crate::solver_models::search::StateCodec;
use crate::variant::SINGLE_DECK_SIZE;
use root::{collect_column_links, decode_collected, matches_shape, stock_card_mask};

pub(super) type Word = [u64; 2];
pub(super) type Code = Packed<Word>;

pub(super) type ClassicLayout = Layout<CLASSIC_COLUMNS, true, false, false>;
pub(super) type WaspLayout = Layout<CLASSIC_COLUMNS, true, false, true>;
pub(super) type MiceLayout = Layout<MAX_COLUMNS, false, true, false>;

pub(super) const DECK: usize = SINGLE_DECK_SIZE as usize;
pub(super) const SUITS_BITS: u32 = SUITS as u32;
pub(super) const STOCK_FLAG_BITS: u32 = 1;
pub(super) const STOCK_BELOW_BITS: u32 = 6;
pub(super) const RESERVES_BITS: u32 = MAX_RESERVES as u32;
pub(super) const PARENT_BITS: u32 = (DECK - SUITS) as u32;
pub(super) const MAX_HIDDEN: u8 = 3;
pub(super) const NO_STOCK_BELOW: u64 = DECK as u64;

/// Column state codes when only kings may enter an empty column (`ANY_EMPTY = false`).
pub(super) const KING_ONLY_COLUMN_BITS: u32 = 4;
pub(super) const KING_ONLY_EMPTY: u64 = 4;
pub(super) const KING_ONLY_FIRST_KING: u64 = 5;
pub(super) const KING_ONLY_STOCK_BASE: u64 = 9;

/// Column state codes when any card may enter an empty column (`ANY_EMPTY = true`).
pub(super) const ANY_EMPTY_COLUMN_BITS: u32 = 6;
pub(super) const ANY_EMPTY_CODE: u64 = 0;
pub(super) const ANY_EMPTY_FIRST_BASE: u64 = 4;

const NON_KING_RANKS: u8 = RANKS - 1;

/// Bit offset (`0..48`) of a non-king card in the 48-bit parent field, or `None` for kings.
#[inline]
pub(super) fn non_king_bit(card: Face) -> Option<u32> {
    let r = rank(card);
    (r < KING).then(|| u32::from(suit(card) * NON_KING_RANKS + r))
}

/// Root-relative packed 128-bit codec parameterized by the variant's shape.
pub(super) struct Layout<
    const ACTIVE_COLUMNS: usize,
    const HAS_STOCK: bool,
    const HAS_RESERVES: bool,
    const ANY_EMPTY: bool,
> {
    pub(super) root: Position,
    pub(super) below: [Face; DECK],
    pub(super) above: [Face; DECK],
    pub(super) stock_mask: u64,
}

impl<
    const ACTIVE_COLUMNS: usize,
    const HAS_STOCK: bool,
    const HAS_RESERVES: bool,
    const ANY_EMPTY: bool,
> Layout<ACTIVE_COLUMNS, HAS_STOCK, HAS_RESERVES, ANY_EMPTY>
{
    pub(super) const COLUMN_BITS: u32 = if ANY_EMPTY {
        ANY_EMPTY_COLUMN_BITS
    } else {
        KING_ONLY_COLUMN_BITS
    };

    pub(super) const PAYLOAD_BITS: u32 = SUITS_BITS
        + if HAS_STOCK { STOCK_FLAG_BITS } else { 0 }
        + if HAS_RESERVES { RESERVES_BITS } else { 0 }
        + ACTIVE_COLUMNS as u32 * Self::COLUMN_BITS
        + if HAS_STOCK {
            MAX_STOCK as u32 * STOCK_BELOW_BITS
        } else {
            0
        }
        + PARENT_BITS;

    pub(super) fn of(root: &Position) -> Option<Self> {
        if !matches_shape::<ACTIVE_COLUMNS, HAS_STOCK, HAS_RESERVES, ANY_EMPTY>(root) {
            return None;
        }
        let (below, above) = collect_column_links(root, ACTIVE_COLUMNS)?;
        let stock_mask = stock_card_mask(root)?;
        let layout = Self {
            root: root.clone(),
            below,
            above,
            stock_mask,
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }

    /// The stock card that `Move::Stock` deals onto `column`, if any.
    pub(super) fn stock_for_column(&self, column: usize) -> Option<Face> {
        let len = usize::from(self.root.stock_len);
        (HAS_STOCK && column < len).then(|| self.root.stock[len - 1 - column])
    }

    pub(super) fn is_stock_card(&self, card: Face) -> bool {
        self.stock_mask
            .checked_shr(u32::from(card))
            .is_some_and(|rest| rest & 1 == 1)
    }

    pub(super) fn stock_index(&self, card: Face) -> Option<usize> {
        if !self.is_stock_card(card) {
            return None;
        }
        let len = usize::from(self.root.stock_len);
        self.root.stock[..len].iter().position(|&s| s == card)
    }
}

impl<
    const ACTIVE_COLUMNS: usize,
    const HAS_STOCK: bool,
    const HAS_RESERVES: bool,
    const ANY_EMPTY: bool,
> StateCodec<Position> for Layout<ACTIVE_COLUMNS, HAS_STOCK, HAS_RESERVES, ANY_EMPTY>
{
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
