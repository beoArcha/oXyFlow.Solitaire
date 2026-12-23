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

mod codec192;
mod parents;
mod root;
mod talon;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(super) use codec192::Code192;
pub(super) use codec192::Layout192;
#[cfg(test)]
use parents::{build_children, build_parents};

use super::position::{COLUMNS, Position};
use crate::rules::BuildRule;
use crate::solver_models::board::Unplaced;
use crate::solver_models::face::{Face, NONE, rank};
use crate::solver_models::packed::{Packed, Writer};
use crate::solver_models::search::StateCodec;
use parents::{PARENT_1BIT_BITS, non_king_bit};
use root::{BASE_BITS, RootData, TALON_BITS, fill_columns};

pub(super) type Word128 = [u64; 2];
pub(super) type Code128 = Packed<Word128>;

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
            parents |= self.column_parents(position, column)?;
        }
        writer.put(PARENT_1BIT_BITS, parents);
        writer.seal(Self::PAYLOAD_BITS)
    }

    fn column_parents(&self, position: &Position, column: usize) -> Option<u64> {
        let mut parents = 0_u64;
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
        Some(parents)
    }

    pub(super) fn decode(&self, code: Code128) -> Option<Position> {
        let mut reader = code.open(Self::PAYLOAD_BITS)?;
        let (mut position, mut unplaced) = self.data.decode_prefix(&mut reader, HAS_TALON)?;
        let parents = reader.take(PARENT_1BIT_BITS);
        fill_columns(&mut position, &mut unplaced, |top, left| {
            self.child_of(top, parents, left)
        })?;
        Some(position)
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
