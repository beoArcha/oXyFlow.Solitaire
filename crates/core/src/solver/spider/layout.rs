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

#[cfg(test)]
mod tests;

use super::position::{COLUMN_CAPACITY, COLUMNS, Position, RUN, RUNS_TO_WIN, STOCK_CAPACITY};
use crate::solver::face::{Face, RANKS};
use crate::solver::search::StateCodec;
use std::mem::size_of;

const SUITS: u8 = 4;
const DECK_FACES: Face = SUITS * RANKS;
const MAX_FACE_UP: usize = COLUMN_CAPACITY;

const CARDS_PER_GROUP: usize = 4;
const BYTES_PER_GROUP: usize = 3;
const CARD_GROUPS: usize = MAX_FACE_UP / CARDS_PER_GROUP;
const CARD_BYTES: usize = CARD_GROUPS * BYTES_PER_GROUP;

const CARD_BITS: u32 = 6;
const CARD_MASK: u8 = (1 << CARD_BITS) - 1;
const TWO_BIT_SHIFT: u32 = 2;
const FOUR_BIT_SHIFT: u32 = 4;
const SIX_BIT_SHIFT: u32 = 6;
const TWO_BIT_MASK: u8 = (1 << TWO_BIT_SHIFT) - 1;
const FOUR_BIT_MASK: u8 = (1 << FOUR_BIT_SHIFT) - 1;

const FACE_UP_LEN_OFFSET: usize = CARD_BYTES;
const FACE_UP_LEN_BYTES: usize = COLUMNS;

const META_OFFSET: usize = FACE_UP_LEN_OFFSET + FACE_UP_LEN_BYTES;
const HIDDEN_BITS: u32 = 3;
const MAX_HIDDEN: usize = (1 << HIDDEN_BITS) - 1;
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
const CHECK_BYTES: usize = CODE_BYTES - PAYLOAD_BYTES;
/// Makes an all-zero code fail the check.
const CHECK_SEED: u8 = 1;

const _: () = assert!(MAX_FACE_UP.is_multiple_of(CARDS_PER_GROUP));
const _: () = assert!(META_BITS.is_multiple_of(u8::BITS));
const _: () = assert!(PAYLOAD_BYTES.is_multiple_of(CHECK_BYTES));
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
        if position.stock_len > self.root.stock_len
            || position.stock_len > STOCK_CAPACITY
            || position.removed < self.root.removed
            || position.removed > RUNS_TO_WIN
            || position.total_cards() != self.total_cards
            || position.stock[..position.stock_len] != self.root.stock[..position.stock_len]
        {
            return None;
        }
        let mut bytes = [0_u8; CODE_BYTES];
        let mut cards = [0_u8; MAX_FACE_UP];
        let mut cursor = 0_usize;
        let mut meta = 0_u64;
        for column in 0..COLUMNS {
            let hidden = usize::from(position.columns.hidden(column));
            let len = position.columns.len(column);
            if hidden > usize::from(self.root.columns.hidden(column))
                || hidden > MAX_HIDDEN
                || len > COLUMN_CAPACITY
            {
                return None;
            }
            let up = len.checked_sub(hidden)?;
            if cursor + up > MAX_FACE_UP {
                return None;
            }
            if position.columns.cards(column)[..hidden] != self.root.columns.cards(column)[..hidden]
            {
                return None;
            }
            let slice = position.columns.face_up(column);
            if slice.iter().any(|&card| card >= DECK_FACES) {
                return None;
            }
            cards[cursor..cursor + up].copy_from_slice(slice);
            cursor += up;
            bytes[FACE_UP_LEN_OFFSET + column] = u8::try_from(up).ok()?;
            meta |= (hidden as u64) << (column as u32 * HIDDEN_BITS);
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

    pub(super) fn decode(&self, code: Code) -> Option<Position> {
        let bytes = &code.0;
        if bytes[CHECK_OFFSET..] != checksum(&bytes[..PAYLOAD_BYTES]) {
            return None;
        }
        let meta = read_meta(&bytes[META_OFFSET..META_OFFSET + META_BYTES]);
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
        let mut cursor = 0_usize;
        for column in 0..COLUMNS {
            let start = hidden[column];
            let end = len[column];
            let up = end - start;
            position
                .columns
                .reset_with_hidden(column, u8::try_from(start).ok()?);
            for &card in &cards[cursor..cursor + up] {
                position.columns.push(column, card);
            }
            cursor += up;
        }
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

fn pack_cards(cards: &[Face; MAX_FACE_UP], count: usize, out: &mut [u8]) {
    let groups = count.div_ceil(CARDS_PER_GROUP);
    for group in 0..groups {
        let src = group * CARDS_PER_GROUP;
        let dst = group * BYTES_PER_GROUP;
        let (c0, c1, c2, c3) = (cards[src], cards[src + 1], cards[src + 2], cards[src + 3]);
        out[dst] = c0 | (c1 << SIX_BIT_SHIFT);
        out[dst + 1] = (c1 >> TWO_BIT_SHIFT) | (c2 << FOUR_BIT_SHIFT);
        out[dst + 2] = (c2 >> FOUR_BIT_SHIFT) | (c3 << TWO_BIT_SHIFT);
    }
}

fn unpack_cards(packed: &[u8], count: usize, out: &mut [Face; MAX_FACE_UP]) -> Option<()> {
    let groups = count.div_ceil(CARDS_PER_GROUP);
    if packed[groups * BYTES_PER_GROUP..]
        .iter()
        .any(|&byte| byte != 0)
    {
        return None;
    }
    for group in 0..groups {
        let src = group * BYTES_PER_GROUP;
        let dst = group * CARDS_PER_GROUP;
        let (b0, b1, b2) = (packed[src], packed[src + 1], packed[src + 2]);
        out[dst] = b0 & CARD_MASK;
        out[dst + 1] = (b0 >> SIX_BIT_SHIFT) | ((b1 & FOUR_BIT_MASK) << TWO_BIT_SHIFT);
        out[dst + 2] = (b1 >> FOUR_BIT_SHIFT) | ((b2 & TWO_BIT_MASK) << FOUR_BIT_SHIFT);
        out[dst + 3] = b2 >> TWO_BIT_SHIFT;
    }
    let unpacked_end = groups * CARDS_PER_GROUP;
    if out[..count].iter().any(|&card| card >= DECK_FACES) {
        return None;
    }
    if out[count..unpacked_end].iter().any(|&card| card != 0) {
        return None;
    }
    Some(())
}

fn read_meta(slice: &[u8]) -> u64 {
    let mut buf = [0_u8; size_of::<u64>()];
    buf[..META_BYTES].copy_from_slice(slice);
    u64::from_le_bytes(buf)
}

fn checksum(payload: &[u8]) -> [u8; CHECK_BYTES] {
    let mut sum = [CHECK_SEED, 0, 0];
    let (chunks, _) = payload.as_chunks::<CHECK_BYTES>();
    for chunk in chunks {
        sum[0] ^= chunk[0];
        sum[1] ^= chunk[1];
        sum[2] ^= chunk[2];
    }
    sum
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
