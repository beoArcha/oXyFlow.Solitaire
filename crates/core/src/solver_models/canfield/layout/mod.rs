//! A Canfield position in 128 bits, relative to the root of the search.
//!
//! | Field | Bits | Value |
//! |---|---|---|
//! | foundations | 4 × 4 | cards home, per suit |
//! | reserve | 4 | cards left, always the bottom ones of the root's |
//! | talon cards | 34 | bit `i`: card `i` of the root talon is still there, in the order it is drawn |
//! | talon cursor | 6 | cards in the waste |
//! | columns | 4 × 6 | the bottom card, or 52 for an empty column |
//! | crossings | 26 | one bit per pair of cards with the same rank and color, see below |
//! | check | 18 | see `packed/mod.rs` |
//!
//! Every column is a built run, so each card that is in no other place lies on one of the two
//! cards one rank up in the other color. The two cards of a pair share these two parents and never
//! lie on the same one, so one bit says for both which lies where: 0 when the card of the first
//! two suits lies on the parent of the first two suits, 1 when it is the other way round.

mod decode;
mod encode;
#[cfg(test)]
mod tests;

use super::position::{COLUMNS, Position, TALON_CAPACITY};
use crate::solver_models::board::SUITS;
use crate::solver_models::face::{Face, NONE, RANKS, is_red, rank};
use crate::solver_models::packed::Packed;
use crate::solver_models::search::StateCodec;

type Word = [u64; 2];
pub(super) type Code = Packed<Word>;

const FOUNDATION_BITS: u32 = 4;
const RESERVE_BITS: u32 = 4;
const TALON_BITS: u32 = TALON_CAPACITY as u32;
const CURSOR_BITS: u32 = 6;
const COLUMN_BITS: u32 = 6;
const COLORS: u32 = 2;
const CROSSING_BITS: u32 = RANKS as u32 * COLORS;
const PAYLOAD_BITS: u32 = SUITS as u32 * FOUNDATION_BITS
    + RESERVE_BITS
    + TALON_BITS
    + CURSOR_BITS
    + COLUMNS as u32 * COLUMN_BITS
    + CROSSING_BITS;

const EMPTY_COLUMN: u64 = 52;

/// The first card of the second two suits, in the order clubs, diamonds, hearts, spades: each two
/// have one suit of each color, so the half tells the cards of a pair apart.
const FIRST_OF_SECOND_HALF: Face = 2 * RANKS;

/// The root the packed positions refer to.
pub(super) struct Layout {
    root: Position,
    talon: [Face; TALON_CAPACITY],
}

fn in_second_half(card: Face) -> bool {
    card >= FIRST_OF_SECOND_HALF
}

/// The bit of the pair that `card` belongs to.
fn crossing_bit(card: Face) -> u64 {
    1 << (u32::from(rank(card)) * COLORS + u32::from(is_red(card)))
}

impl Layout {
    /// The layout for the search from `root`, or `None` when `root` does not come back unchanged.
    pub(super) fn of(root: &Position) -> Option<Self> {
        let mut talon = [NONE; TALON_CAPACITY];
        let (cards, _) = root.talon.in_order();
        for (slot, card) in talon.iter_mut().zip(cards) {
            *slot = card;
        }
        let layout = Self {
            root: root.clone(),
            talon,
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }
}

impl StateCodec<Position> for Layout {
    type Code = Code;

    fn encode(&self, position: &Position) -> Option<Code> {
        Layout::encode(self, position)
    }

    fn decode(&self, code: &Code) -> Option<Position> {
        Layout::decode(self, *code)
    }
}
