//! 6-bit card packing, column encoding, and checksum helpers for Spider [`Layout`].

use super::super::position::{COLUMN_CAPACITY, Position};
use crate::solver::face::{Face, RANKS};
use std::mem::size_of;

const SUITS: u8 = 4;
pub(super) const DECK_FACES: Face = SUITS * RANKS;
pub(super) const MAX_FACE_UP: usize = COLUMN_CAPACITY;

pub(super) const CARDS_PER_GROUP: usize = 4;
pub(super) const BYTES_PER_GROUP: usize = 3;
const CARD_GROUPS: usize = MAX_FACE_UP / CARDS_PER_GROUP;
pub(super) const CARD_BYTES: usize = CARD_GROUPS * BYTES_PER_GROUP;

const CARD_BITS: u32 = 6;
pub(super) const CARD_MASK: u8 = (1 << CARD_BITS) - 1;
const TWO_BIT_SHIFT: u32 = 2;
pub(super) const FOUR_BIT_SHIFT: u32 = 4;
const SIX_BIT_SHIFT: u32 = 6;
const TWO_BIT_MASK: u8 = (1 << TWO_BIT_SHIFT) - 1;
const FOUR_BIT_MASK: u8 = (1 << FOUR_BIT_SHIFT) - 1;

pub(super) const HIDDEN_BITS: u32 = 3;
pub(super) const MAX_HIDDEN: usize = (1 << HIDDEN_BITS) - 1;
/// Makes an all-zero code fail the check.
const CHECK_SEED: u8 = 1;
pub(super) const CHECK_BYTES: usize = 3;

const _: () = assert!(MAX_FACE_UP.is_multiple_of(CARDS_PER_GROUP));

fn checked_hidden_and_up(
    root: &Position,
    position: &Position,
    column: usize,
) -> Option<(usize, usize)> {
    let hidden = usize::from(position.columns.hidden(column));
    let len = position.columns.len(column);
    if hidden > usize::from(root.columns.hidden(column))
        || hidden > MAX_HIDDEN
        || len > COLUMN_CAPACITY
    {
        return None;
    }
    let up = len.checked_sub(hidden)?;
    if position.columns.cards(column)[..hidden] != root.columns.cards(column)[..hidden] {
        return None;
    }
    Some((hidden, up))
}

pub(super) fn encode_column(
    root: &Position,
    position: &Position,
    column: usize,
    cards: &mut [Face; MAX_FACE_UP],
    cursor: &mut usize,
) -> Option<(u8, u64)> {
    let (hidden, up) = checked_hidden_and_up(root, position, column)?;
    if *cursor + up > MAX_FACE_UP {
        return None;
    }
    let slice = position.columns.face_up(column);
    if slice.iter().any(|&card| card >= DECK_FACES) {
        return None;
    }
    cards[*cursor..*cursor + up].copy_from_slice(slice);
    *cursor += up;
    Some((
        u8::try_from(up).ok()?,
        (hidden as u64) << (column as u32 * HIDDEN_BITS),
    ))
}

pub(super) fn pack_cards(cards: &[Face; MAX_FACE_UP], count: usize, out: &mut [u8]) {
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

pub(super) fn unpack_cards(
    packed: &[u8],
    count: usize,
    out: &mut [Face; MAX_FACE_UP],
) -> Option<()> {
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

pub(super) fn read_meta(slice: &[u8], meta_bytes: usize) -> u64 {
    let mut buf = [0_u8; size_of::<u64>()];
    buf[..meta_bytes].copy_from_slice(slice);
    u64::from_le_bytes(buf)
}

pub(super) fn checksum(payload: &[u8]) -> [u8; CHECK_BYTES] {
    let mut sum = [CHECK_SEED, 0, 0];
    let (chunks, _) = payload.as_chunks::<CHECK_BYTES>();
    for chunk in chunks {
        sum[0] ^= chunk[0];
        sum[1] ^= chunk[1];
        sum[2] ^= chunk[2];
    }
    sum
}
