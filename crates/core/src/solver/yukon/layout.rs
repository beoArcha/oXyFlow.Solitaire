//! Packed Yukon-family positions in 128 or 192 bits, relative to the root of the search.
//!
//! Any face-up card not at the base of a column sits either on the card directly beneath it in
//! `root` (`0`) or on one of its legal build parents under `BuildRule` (`1..=3`).
//!
//! | Layout | Variants | Fields (bits) | Payload | Check | Word |
//! |---|---|---|---|---|---|
//! | `Layout128<false>` | Russian | foundations 16, columns 28, parents 48 | 92 | 36 | `[u64; 2]` |
//! | `Layout128<true>` | Australian | foundations 16, columns 28, talon 29, parents 48 | 121 | 7 | `[u64; 2]` |
//! | `Layout192` | Classic, Alaska, Moosehide | foundations 16, columns 28, parents 104 | 148 | 44 | `[u64; 3]` |

mod parents;
mod root;
#[cfg(test)]
mod tests;

use super::position::{COLUMNS, Position};
use crate::rules::BuildRule;
use crate::solver::face::{Face, NONE, rank};
use crate::solver::packed::{Packed, Writer};
use crate::solver::search::StateCodec;
use parents::{
    PARENT_1BIT_BITS, PARENT_2BIT_HI_BITS, PARENT_2BIT_LO_BITS, build_children, build_parents,
    get_code2, non_king_bit, set_code2,
};
use root::{BASE_BITS, RootData, TALON_BITS, Unplaced};

pub(super) type Word128 = [u64; 2];
pub(super) type Word192 = [u64; 3];
pub(super) type Code128 = Packed<Word128>;
pub(super) type Code192 = Packed<Word192>;

const PAYLOAD_192_BITS: u32 = BASE_BITS + PARENT_2BIT_LO_BITS + PARENT_2BIT_HI_BITS;

/// 128-bit codec for `DownSameSuit` variants: Russian (`HAS_TALON = false`, 92-bit payload) and
/// Australian Patience (`HAS_TALON = true`, 121-bit payload).
pub(super) struct Layout128<const HAS_TALON: bool> {
    data: RootData,
}

impl<const HAS_TALON: bool> Layout128<HAS_TALON> {
    pub(super) const PAYLOAD_BITS: u32 =
        BASE_BITS + if HAS_TALON { TALON_BITS } else { 0 } + PARENT_1BIT_BITS;

    pub(super) fn of(root: &Position) -> Option<Self> {
        if root.build() != BuildRule::DownSameSuit {
            return None;
        }
        let layout = Self {
            data: RootData::from_root(root, HAS_TALON)?,
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }

    pub(super) fn encode(&self, position: &Position) -> Option<Code128> {
        let mut writer = Writer::<Word128>::default();
        self.data.write_prefix(&mut writer, position, HAS_TALON)?;
        let mut parents = 0_u64;
        for column in 0..COLUMNS {
            for pair in position.columns.face_up(column).windows(2) {
                let (below, above) = (pair[0], pair[1]);
                if below == self.data.below[usize::from(above)] {
                    continue;
                }
                let bit = non_king_bit(above)?;
                if below != above + 1 {
                    return None;
                }
                parents |= 1_u64 << bit;
            }
        }
        writer.put(PARENT_1BIT_BITS, parents);
        writer.seal(Self::PAYLOAD_BITS)
    }

    pub(super) fn decode(&self, code: Code128) -> Option<Position> {
        let mut reader = code.open(Self::PAYLOAD_BITS)?;
        let (mut position, mut unplaced) = self.data.decode_prefix(&mut reader, HAS_TALON)?;
        let parents = reader.take(PARENT_1BIT_BITS);
        for column in 0..COLUMNS {
            while let Some(card) = position
                .columns
                .top(column)
                .and_then(|top| self.child_of(top, parents, &unplaced))
            {
                position.columns.push(column, unplaced.take(card)?);
            }
        }
        (unplaced.0 == 0).then_some(position)
    }

    fn child_of(&self, top: Face, parents: u64, unplaced: &Unplaced) -> Option<Face> {
        let root_child = self.data.above[usize::from(top)];
        if root_child != NONE
            && unplaced.has(root_child)
            && non_king_bit(root_child).is_none_or(|bit| (parents >> bit) & 1 == 0)
        {
            return Some(root_child);
        }
        if rank(top) == 0 {
            return None;
        }
        let build_child = top - 1;
        let bit = non_king_bit(build_child)?;
        (unplaced.has(build_child) && (parents >> bit) & 1 == 1).then_some(build_child)
    }
}

impl<const HAS_TALON: bool> StateCodec<Position> for Layout128<HAS_TALON> {
    type Code = Code128;

    #[inline]
    fn encode(&self, position: &Position) -> Option<Code128> {
        Layout128::encode(self, position)
    }

    #[inline]
    fn decode(&self, code: &Code128) -> Option<Position> {
        Layout128::decode(self, *code)
    }
}

/// 192-bit codec for Classic, Alaska and Moosehide (148-bit payload, 44 check bits).
pub(super) struct Layout192 {
    data: RootData,
}

impl Layout192 {
    pub(super) const PAYLOAD_BITS: u32 = PAYLOAD_192_BITS;

    pub(super) fn of(root: &Position) -> Option<Self> {
        if root.build() == BuildRule::DownSameSuit {
            return None;
        }
        let layout = Self {
            data: RootData::from_root(root, false)?,
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }

    pub(super) fn encode(&self, position: &Position) -> Option<Code192> {
        let mut writer = Writer::<Word192>::default();
        self.data.write_prefix(&mut writer, position, false)?;
        let build = self.data.root.build();
        let mut parents = [0_u64; 2];
        for column in 0..COLUMNS {
            for pair in position.columns.face_up(column).windows(2) {
                let (below, above) = (pair[0], pair[1]);
                if below == self.data.below[usize::from(above)] {
                    continue;
                }
                let slot = build_parents(build, above)
                    .into_iter()
                    .position(|candidate| candidate == below)?;
                set_code2(&mut parents, above, u64::try_from(slot + 1).ok()?);
            }
        }
        writer.put(PARENT_2BIT_LO_BITS, parents[0]);
        writer.put(PARENT_2BIT_HI_BITS, parents[1]);
        writer.seal(Self::PAYLOAD_BITS)
    }

    pub(super) fn decode(&self, code: Code192) -> Option<Position> {
        let mut reader = code.open(Self::PAYLOAD_BITS)?;
        let (mut position, mut unplaced) = self.data.decode_prefix(&mut reader, false)?;
        let parents = [
            reader.take(PARENT_2BIT_LO_BITS),
            reader.take(PARENT_2BIT_HI_BITS),
        ];
        for column in 0..COLUMNS {
            while let Some(card) = position
                .columns
                .top(column)
                .and_then(|top| self.child_of(top, parents, &unplaced))
            {
                position.columns.push(column, unplaced.take(card)?);
            }
        }
        (unplaced.0 == 0).then_some(position)
    }

    fn child_of(&self, top: Face, parents: [u64; 2], unplaced: &Unplaced) -> Option<Face> {
        let root_child = self.data.above[usize::from(top)];
        if root_child != NONE && unplaced.has(root_child) && get_code2(parents, root_child) == 0 {
            return Some(root_child);
        }
        let build = self.data.root.build();
        for child in build_children(build, top) {
            if child == NONE || !unplaced.has(child) {
                continue;
            }
            let Some(slot) = get_code2(parents, child).checked_sub(1) else {
                continue;
            };
            let matched = build_parents(build, child)
                .get(usize::try_from(slot).ok()?)
                .is_some_and(|&parent| parent == top);
            if matched {
                return Some(child);
            }
        }
        None
    }
}

impl StateCodec<Position> for Layout192 {
    type Code = Code192;

    #[inline]
    fn encode(&self, position: &Position) -> Option<Code192> {
        Layout192::encode(self, position)
    }

    #[inline]
    fn decode(&self, code: &Code192) -> Option<Position> {
        Layout192::decode(self, *code)
    }
}
