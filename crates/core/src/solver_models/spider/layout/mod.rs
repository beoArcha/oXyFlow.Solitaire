//! A Spider position in 96 bytes, relative to the root of the search.
//!
//! | Field | Bytes | Value |
//! |---|---|---|
//! | face-up cards | 0..78 | up to 104 cards at 6 bits each (4 cards in 3 bytes), column by column; unused slots zero |
//! | face-up lengths | 78..88 | 10 × `u8`, face-up card count per column |
//! | metadata | 88..93 | little-endian 40 bits: 10 × 3-bit hidden counts (`0..=7`), 6-bit `stock_len` (`0..=50`), 4-bit `removed` (`0..=8`) |
//! | check | 93..96 | 3-byte XOR fold of bytes `0..93` seeded with `[1, 0, 0]` |
//!
//! Face-down cards and stock order never change during a search and stay on the root.

mod cards;
#[cfg(test)]
mod tests;

use super::position::{COLUMN_CAPACITY, COLUMNS, Position, RUN, RUNS_TO_WIN, STOCK_CAPACITY};
use crate::solver_models::face::Face;
use crate::solver_models::search::StateCodec;
#[cfg(test)]
use cards::{BYTES_PER_GROUP, CARD_MASK, CARDS_PER_GROUP, DECK_FACES, FOUR_BIT_SHIFT, MAX_HIDDEN};
use cards::{
    CARD_BYTES, CHECK_BYTES, HIDDEN_BITS, MAX_FACE_UP, checksum, encode_column, pack_cards,
    read_meta, unpack_cards,
};
use std::mem::size_of;

const FACE_UP_LEN_OFFSET: usize = CARD_BYTES;
const FACE_UP_LEN_BYTES: usize = COLUMNS;

const META_OFFSET: usize = FACE_UP_LEN_OFFSET + FACE_UP_LEN_BYTES;
const HIDDEN_MASK: u64 = (1 << HIDDEN_BITS) - 1;
const STOCK_SHIFT: u32 = COLUMNS as u32 * HIDDEN_BITS;
const STOCK_BITS: u32 = 6;
const STOCK_MASK: u64 = (1 << STOCK_BITS) - 1;
const REMOVED_SHIFT: u32 = STOCK_SHIFT + STOCK_BITS;
const REMOVED_BITS: u32 = 4;
const REMOVED_MASK: u64 = (1 << REMOVED_BITS) - 1;
const META_BITS: u32 = REMOVED_SHIFT + REMOVED_BITS;
const META_BYTES: usize = (META_BITS / u8::BITS) as usize;

const PAYLOAD_BYTES: usize = META_OFFSET + META_BYTES;
pub(super) const CODE_BYTES: usize = 96;
const CHECK_OFFSET: usize = PAYLOAD_BYTES;

const _: () = assert!(META_BITS.is_multiple_of(u8::BITS));
const _: () = assert!(PAYLOAD_BYTES.is_multiple_of(CHECK_BYTES));
const _: () = assert!(CODE_BYTES - PAYLOAD_BYTES == CHECK_BYTES);
const _: () = assert!(size_of::<Code>() == CODE_BYTES);

/// A flat 96-byte encoded Spider position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Code([u8; CODE_BYTES]);

#[cfg(test)]
impl Code {
    pub(super) const BITS: u32 = CODE_BYTES as u32 * u8::BITS;

    pub(super) fn with_flipped_bit(mut self, bit: u32) -> Self {
        let byte = usize::try_from(bit / u8::BITS).unwrap_or(CODE_BYTES);
        if let Some(slot) = self.0.get_mut(byte) {
            *slot ^= 1 << (bit % u8::BITS);
        }
        self
    }

    pub(super) fn from_payload(payload: [u8; PAYLOAD_BYTES]) -> Self {
        let mut bytes = [0; CODE_BYTES];
        bytes[..PAYLOAD_BYTES].copy_from_slice(&payload);
        bytes[CHECK_OFFSET..].copy_from_slice(&checksum(&payload));
        Self(bytes)
    }
}

/// The root that flat Spider codes refer to.
pub(super) struct Layout {
    root: Position,
    total_cards: usize,
}

impl Layout {
    /// The layout for the search from `root`, or `None` when `root` does not round-trip unchanged.
    pub(super) fn of(root: &Position) -> Option<Self> {
        let layout = Self {
            root: root.clone(),
            total_cards: root.total_cards(),
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }

    pub(super) fn encode(&self, position: &Position) -> Option<Code> {
        if !self.header_matches(position) {
            return None;
        }
        let mut bytes = [0_u8; CODE_BYTES];
        let mut cards = [0_u8; MAX_FACE_UP];
        let mut cursor = 0_usize;
        let mut meta = 0_u64;
        for column in 0..COLUMNS {
            let (up, hidden_bits) =
                encode_column(&self.root, position, column, &mut cards, &mut cursor)?;
            bytes[FACE_UP_LEN_OFFSET + column] = up;
            meta |= hidden_bits;
        }
        pack_cards(&cards, cursor, &mut bytes[..CARD_BYTES]);
        meta |= (position.stock_len as u64) << STOCK_SHIFT;
        meta |= u64::from(position.removed) << REMOVED_SHIFT;
        bytes[META_OFFSET..META_OFFSET + META_BYTES]
            .copy_from_slice(&meta.to_le_bytes()[..META_BYTES]);
        let check = checksum(&bytes[..PAYLOAD_BYTES]);
        bytes[CHECK_OFFSET..].copy_from_slice(&check);
        Some(Code(bytes))
    }

    fn header_matches(&self, position: &Position) -> bool {
        position.deal_empty == self.root.deal_empty
            && position.columns_alike == self.root.columns_alike
            && position.stock_len <= self.root.stock_len
            && position.stock_len <= STOCK_CAPACITY
            && position.removed >= self.root.removed
            && position.removed <= RUNS_TO_WIN
            && position.total_cards() == self.total_cards
            && position.stock[..position.stock_len] == self.root.stock[..position.stock_len]
    }

    pub(super) fn decode(&self, code: Code) -> Option<Position> {
        let bytes = &code.0;
        if bytes[CHECK_OFFSET..] != checksum(&bytes[..PAYLOAD_BYTES]) {
            return None;
        }
        let meta = read_meta(&bytes[META_OFFSET..META_OFFSET + META_BYTES], META_BYTES);
        let stock_len = ((meta >> STOCK_SHIFT) & STOCK_MASK) as usize;
        let removed = ((meta >> REMOVED_SHIFT) & REMOVED_MASK) as u8;
        if stock_len > self.root.stock_len || removed < self.root.removed || removed > RUNS_TO_WIN {
            return None;
        }
        let (hidden, len, total_up) = self.read_lengths(bytes, meta, stock_len, removed)?;
        let mut cards = [0_u8; MAX_FACE_UP];
        unpack_cards(&bytes[..CARD_BYTES], total_up, &mut cards)?;
        let mut position = self.root.clone();
        position.stock_len = stock_len;
        position.removed = removed;
        decode_columns(&mut position, &hidden, &len, &cards)?;
        Some(position)
    }

    fn read_lengths(
        &self,
        bytes: &[u8; CODE_BYTES],
        meta: u64,
        stock_len: usize,
        removed: u8,
    ) -> Option<([usize; COLUMNS], [usize; COLUMNS], usize)> {
        let mut hidden = [0_usize; COLUMNS];
        let mut len = [0_usize; COLUMNS];
        let mut total_hidden = 0_usize;
        let mut total_up = 0_usize;
        for column in 0..COLUMNS {
            let down = ((meta >> (column as u32 * HIDDEN_BITS)) & HIDDEN_MASK) as usize;
            if down > usize::from(self.root.columns.hidden(column)) {
                return None;
            }
            let up = usize::from(bytes[FACE_UP_LEN_OFFSET + column]);
            let col_len = down + up;
            if col_len > COLUMN_CAPACITY {
                return None;
            }
            hidden[column] = down;
            len[column] = col_len;
            total_hidden += down;
            total_up += up;
        }
        if total_up > MAX_FACE_UP {
            return None;
        }
        let total = total_hidden + total_up + stock_len + RUN * usize::from(removed);
        (total == self.total_cards).then_some((hidden, len, total_up))
    }
}

fn decode_columns(
    position: &mut Position,
    hidden: &[usize; COLUMNS],
    len: &[usize; COLUMNS],
    cards: &[Face; MAX_FACE_UP],
) -> Option<()> {
    let mut cursor = 0_usize;
    for column in 0..COLUMNS {
        let start = hidden[column];
        let up = len[column] - start;
        position
            .columns
            .reset_with_hidden(column, u8::try_from(start).ok()?);
        for &card in &cards[cursor..cursor + up] {
            position.columns.push(column, card);
        }
        cursor += up;
    }
    Some(())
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
