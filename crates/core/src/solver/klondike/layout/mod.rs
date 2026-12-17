//! A Klondike position in 128 bits, relative to the root of the search.
//!
//! | Field | Bits | Value |
//! |---|---|---|
//! | foundations | 4 × 4 | cards home, per suit |
//! | talon cards | 24 | bit `i`: card `i` of the root talon is still there, in the order it is drawn |
//! | talon cursor | 5 | cards in the waste |
//! | columns | 7 × 4 | 0-6: that many face-down cards, and the first face-up card is the one the root has there; 7: empty; 8-11: no face-down card, and the king of suit 0-3 at the bottom |
//! | parents | 11 × 4 | per rank from two to queen and suit: 1 when the card lies on the hearts or spades card that fits, 0 for the diamonds or clubs one; 0 when it lies on no card |
//! | check | 11 | see `packed.rs` |
//!
//! Every card that is in no other place lies on one of its two parents, so the columns grow back
//! from their first face-up cards. This holds because only a king goes to an empty column, a card
//! is turned over as soon as it is uncovered, and an ace on top of a column goes home at once. A two
//! needs a bit: it may wait on a three while its ace is buried.

mod decode;
#[cfg(test)]
mod tests;

use super::position::{COLUMNS, Position, SUITS, TALON_CAPACITY};
use crate::solver::board::root_column_state;
use crate::solver::face::{Face, NONE, RANKS, rank, suit};
#[cfg(test)]
use crate::solver::packed::Writer;
use crate::solver::packed::{Packed, Writer as PackedWriter};
use crate::solver::search::StateCodec;

pub(super) type Word = [u64; 2];
pub(super) type Code = Packed<Word>;

const FOUNDATION_BITS: u32 = 4;
const TALON_BITS: u32 = 24;
const CURSOR_BITS: u32 = 5;
const COLUMN_BITS: u32 = 4;
const PARENT_BITS: u32 = 44;
const PAYLOAD_BITS: u32 = SUITS as u32 * FOUNDATION_BITS
    + TALON_BITS
    + CURSOR_BITS
    + COLUMNS as u32 * COLUMN_BITS
    + PARENT_BITS;

const MAX_HIDDEN: u8 = 6;
const EMPTY_COLUMN: u64 = 7;
const FIRST_KING: u64 = 8;

/// The first card of the second pair of suits, in the order clubs, diamonds, hearts, spades: each pair
/// has one suit of each color, so the pair tells the two parents of a card apart.
const FIRST_OF_SECOND_PAIR: Face = 2 * RANKS;

/// The lowest rank that can lie on another card for longer than a step: the two.
const LOWEST_CHILD: u8 = 1;

/// The root the packed positions refer to.
pub(super) struct Layout {
    root: Position,
    talon: [Face; TALON_CAPACITY],
}

fn parent_bit(child: Face) -> Option<u32> {
    let row = rank(child).checked_sub(LOWEST_CHILD)?;
    Some(u32::from(row) * SUITS as u32 + u32::from(suit(child)))
}

fn in_second_pair(card: Face) -> u64 {
    u64::from(card >= FIRST_OF_SECOND_PAIR)
}

impl Layout {
    /// The layout for the search from `root`, or `None` when `root` does not come back from it
    /// unchanged: cards missing, or a face-up run that no game could build.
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

    pub(super) fn encode(&self, position: &Position) -> Option<Code> {
        let mut writer = PackedWriter::<Word>::default();
        for height in position.foundations.heights() {
            writer.put(FOUNDATION_BITS, u64::from(height));
        }
        let (cards, drawn) = position.talon.in_order();
        writer.put(TALON_BITS, self.talon_set(cards)?);
        writer.put(CURSOR_BITS, u64::try_from(drawn).ok()?);
        let mut parents = 0;
        for column in 0..COLUMNS {
            self.encode_column(position, column, &mut writer, &mut parents)?;
        }
        writer.put(PARENT_BITS, parents);
        writer.seal(PAYLOAD_BITS)
    }

    fn encode_column(
        &self,
        position: &Position,
        column: usize,
        writer: &mut PackedWriter<Word>,
        parents: &mut u64,
    ) -> Option<()> {
        let state = root_column_state(
            &self.root.columns,
            &position.columns,
            column,
            MAX_HIDDEN,
            EMPTY_COLUMN,
            FIRST_KING,
        )?;
        writer.put(COLUMN_BITS, state);
        for pair in position.columns.face_up(column).windows(2) {
            *parents |= in_second_pair(pair[0]).checked_shl(parent_bit(pair[1])?)?;
        }
        Some(())
    }

    /// Which cards of the root talon `cards` still has. `None` when their order is not the root's.
    fn talon_set(&self, cards: impl Iterator<Item = Face>) -> Option<u64> {
        let mut set = 0;
        let mut root = (0..).zip(self.talon);
        for card in cards {
            let (at, _) = root.find(|&(_, other)| other == card)?;
            set |= 1 << at;
        }
        Some(set)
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
