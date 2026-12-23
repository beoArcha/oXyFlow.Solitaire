//! A Klondike position in 128 or 192 bits, relative to the root of the search.
//!
//! | Field | Bits | Value |
//! |---|---|---|
//! | foundations | 4 × 4 | cards home, per suit |
//! | talon cards | 24 | bit `i`: card `i` of the root talon is still there, in the order it is drawn |
//! | talon cursor | 5 | cards in the waste |
//! | passes left | 0 or 2 | omitted when unlimited; remaining recycles `0..=2` when limited |
//! | columns | 7 × 4 or 7 × 6 | 0-6: root face-down count and base; 7: empty; 8-11: king of suit 0-3 (default) or 8-59: any card `0..52` (`klondike_any_empty`) with no face-down cards |
//! | parents | 11 × 4 | per rank from two to queen and suit: 1 when the card lies on the hearts or spades card that fits, 0 for the diamonds or clubs one; 0 when it lies on no card |
//! | check | 9-11 or 59-61 | see `packed.rs` |
//!
//! Every card that is in no other place lies on one of its two parents, so the columns grow back
//! from their first face-up cards. With default and limited-passes-only rules this fits in 128
//! bits (117 or 119 payload bits); `klondike_any_empty` widens each column base to 6 bits and
//! uses 192 bits (131 or 133 payload bits).

mod decode;
mod encode;
#[cfg(test)]
mod tests;

use super::position::{COLUMNS, Position, SUITS, TALON_CAPACITY};
use crate::solver_models::face::{Face, NONE, RANKS, rank, suit};
#[cfg(test)]
use crate::solver_models::packed::Writer;
use crate::solver_models::packed::{Packed, Word as PackedWord};
use crate::solver_models::search::StateCodec;
use std::marker::PhantomData;

pub(super) type Word = [u64; 2];
pub(super) type Word192 = [u64; 3];
#[cfg(test)]
pub(super) type Code = Packed<Word>;
#[cfg(test)]
pub(super) type Code192 = Packed<Word192>;

const FOUNDATION_BITS: u32 = 4;
const TALON_BITS: u32 = 24;
const CURSOR_BITS: u32 = 5;
const PASSES_BITS: u32 = 2;
const COLUMN_BITS_KING: u32 = 4;
const COLUMN_BITS_ANY: u32 = 6;
const PARENT_BITS: u32 = 44;

const BASE_FIXED_BITS: u32 =
    SUITS as u32 * FOUNDATION_BITS + TALON_BITS + CURSOR_BITS + PARENT_BITS;
#[cfg(test)]
const PAYLOAD_BITS: u32 = BASE_FIXED_BITS + COLUMNS as u32 * COLUMN_BITS_KING;
#[cfg(test)]
const PAYLOAD_BITS_192: u32 = BASE_FIXED_BITS + COLUMNS as u32 * COLUMN_BITS_ANY;

const MAX_HIDDEN: u8 = 6;
const EMPTY_COLUMN: u64 = 7;
const FIRST_BASE: u64 = 8;

/// The first card of the second pair of suits, in the order clubs, diamonds, hearts, spades: each pair
/// has one suit of each color, so the pair tells the two parents of a card apart.
const FIRST_OF_SECOND_PAIR: Face = 2 * RANKS;

/// The lowest rank that can lie on another card for longer than a step: the two.
const LOWEST_CHILD: u8 = 1;

pub(super) trait KlondikeWord: PackedWord {
    const ANY_EMPTY: bool;
    const COLUMN_BITS: u32;
    const BASE_PAYLOAD_BITS: u32;
}

impl KlondikeWord for Word {
    const ANY_EMPTY: bool = false;
    const COLUMN_BITS: u32 = COLUMN_BITS_KING;
    const BASE_PAYLOAD_BITS: u32 = BASE_FIXED_BITS + COLUMNS as u32 * COLUMN_BITS_KING;
}

impl KlondikeWord for Word192 {
    const ANY_EMPTY: bool = true;
    const COLUMN_BITS: u32 = COLUMN_BITS_ANY;
    const BASE_PAYLOAD_BITS: u32 = BASE_FIXED_BITS + COLUMNS as u32 * COLUMN_BITS_ANY;
}

/// The root the packed positions refer to.
pub(super) struct Layout<W: KlondikeWord = Word> {
    root: Position,
    talon: [Face; TALON_CAPACITY],
    _word: PhantomData<W>,
}

fn parent_bit(child: Face) -> Option<u32> {
    let row = rank(child).checked_sub(LOWEST_CHILD)?;
    Some(u32::from(row) * SUITS as u32 + u32::from(suit(child)))
}

fn in_second_pair(card: Face) -> u64 {
    u64::from(card >= FIRST_OF_SECOND_PAIR)
}

impl<W: KlondikeWord> Layout<W> {
    /// The layout for the search from `root`, or `None` when `root` uses the other word width or
    /// does not come back unchanged (cards missing, or a face-up run that no game could build).
    pub(super) fn of(root: &Position) -> Option<Self> {
        if root.any_empty != W::ANY_EMPTY {
            return None;
        }
        let mut talon = [NONE; TALON_CAPACITY];
        let (cards, _) = root.talon.in_order();
        for (slot, card) in talon.iter_mut().zip(cards) {
            *slot = card;
        }
        let layout = Self {
            root: root.clone(),
            talon,
            _word: PhantomData,
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }

    pub(super) fn payload_bits(&self) -> u32 {
        let extra = if self.root.talon.recycles_left().is_some() {
            PASSES_BITS
        } else {
            0
        };
        W::BASE_PAYLOAD_BITS + extra
    }
}

impl<W: KlondikeWord> StateCodec<Position> for Layout<W> {
    type Code = Packed<W>;

    fn encode(&self, position: &Position) -> Option<Packed<W>> {
        Layout::encode(self, position)
    }

    fn decode(&self, code: &Packed<W>) -> Option<Position> {
        Layout::decode(self, *code)
    }
}
