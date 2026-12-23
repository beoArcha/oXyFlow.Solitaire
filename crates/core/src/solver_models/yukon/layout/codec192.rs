use super::super::position::{COLUMNS, Position};
use super::parents::{
    PARENT_2BIT_HI_BITS, PARENT_2BIT_LO_BITS, build_children, build_parents, get_code2, set_code2,
};
use super::root::{BASE_BITS, RootData, fill_columns};
use crate::rules::BuildRule;
use crate::solver_models::board::Unplaced;
use crate::solver_models::face::{Face, NONE};
use crate::solver_models::packed::{Packed, Writer};
use crate::solver_models::search::StateCodec;

pub(super) type Word192 = [u64; 3];
pub(in crate::solver_models::yukon) type Code192 = Packed<Word192>;

const PAYLOAD_192_BITS: u32 = BASE_BITS + PARENT_2BIT_LO_BITS + PARENT_2BIT_HI_BITS;

/// 192-bit codec for Classic, Alaska and Moosehide (148-bit payload, 44 check bits).
pub(in crate::solver_models::yukon) struct Layout192 {
    data: RootData,
}

impl Layout192 {
    pub(super) const PAYLOAD_BITS: u32 = PAYLOAD_192_BITS;

    pub(in crate::solver_models::yukon) fn of(root: &Position) -> Option<Self> {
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
            self.encode_column_parents(build, position, column, &mut parents)?;
        }
        writer.put(PARENT_2BIT_LO_BITS, parents[0]);
        writer.put(PARENT_2BIT_HI_BITS, parents[1]);
        writer.seal(Self::PAYLOAD_BITS)
    }

    fn encode_column_parents(
        &self,
        build: BuildRule,
        position: &Position,
        column: usize,
        parents: &mut [u64; 2],
    ) -> Option<()> {
        for pair in position.columns.face_up(column).windows(2) {
            let (below, above) = (pair[0], pair[1]);
            if below == self.data.below[usize::from(above)] {
                continue;
            }
            let slot = build_parents(build, above)
                .into_iter()
                .position(|candidate| candidate == below)?;
            set_code2(parents, above, u64::try_from(slot + 1).ok()?);
        }
        Some(())
    }

    pub(super) fn decode(&self, code: Code192) -> Option<Position> {
        let mut reader = code.open(Self::PAYLOAD_BITS)?;
        let (mut position, mut unplaced) = self.data.decode_prefix(&mut reader, false)?;
        let parents = [
            reader.take(PARENT_2BIT_LO_BITS),
            reader.take(PARENT_2BIT_HI_BITS),
        ];
        fill_columns(&mut position, &mut unplaced, |top, left| {
            self.child_of(top, parents, left)
        })?;
        Some(position)
    }

    fn child_of(&self, top: Face, parents: [u64; 2], unplaced: &Unplaced) -> Option<Face> {
        let root_child = self.data.above[usize::from(top)];
        if root_child != NONE && unplaced.has(root_child) && get_code2(parents, root_child) == 0 {
            return Some(root_child);
        }
        let build = self.data.root.build();
        build_children(build, top)
            .into_iter()
            .find(|&child| self.matches_build_child(build, top, parents, unplaced, child))
    }

    fn matches_build_child(
        &self,
        build: BuildRule,
        top: Face,
        parents: [u64; 2],
        unplaced: &Unplaced,
        child: Face,
    ) -> bool {
        if child == NONE || !unplaced.has(child) {
            return false;
        }
        let Some(slot) = get_code2(parents, child)
            .checked_sub(1)
            .and_then(|s| usize::try_from(s).ok())
        else {
            return false;
        };
        build_parents(build, child)
            .get(slot)
            .is_some_and(|&parent| parent == top)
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
