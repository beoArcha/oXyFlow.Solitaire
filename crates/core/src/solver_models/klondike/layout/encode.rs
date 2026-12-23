use super::super::position::{COLUMNS, Position};
use super::{
    CURSOR_BITS, EMPTY_COLUMN, FIRST_BASE, FOUNDATION_BITS, KlondikeWord, Layout, MAX_HIDDEN,
    PARENT_BITS, PASSES_BITS, TALON_BITS, in_second_pair, parent_bit,
};
use crate::solver_models::board::root_column_state_for;
use crate::solver_models::face::Face;
use crate::solver_models::packed::{Packed, Writer as PackedWriter};

impl<W: KlondikeWord> Layout<W> {
    fn matches_root(&self, position: &Position) -> bool {
        (
            position.any_empty,
            position.draw,
            position.talon.recycles_left().is_some(),
        ) == (
            self.root.any_empty,
            self.root.draw,
            self.root.talon.recycles_left().is_some(),
        )
    }

    fn put_passes(&self, position: &Position, writer: &mut PackedWriter<W>) -> Option<()> {
        let Some(max) = self.root.talon.recycles_left() else {
            return Some(());
        };
        let left = position.talon.recycles_left()?;
        (left <= max).then(|| writer.put(PASSES_BITS, u64::from(left)))
    }

    pub(super) fn encode(&self, position: &Position) -> Option<Packed<W>> {
        self.matches_root(position).then_some(())?;
        let mut writer = PackedWriter::<W>::default();
        for height in position.foundations.heights() {
            writer.put(FOUNDATION_BITS, u64::from(height));
        }
        let (cards, drawn) = position.talon.in_order();
        writer.put(TALON_BITS, self.talon_set(cards)?);
        writer.put(CURSOR_BITS, u64::try_from(drawn).ok()?);
        self.put_passes(position, &mut writer)?;
        let mut parents = 0;
        for column in 0..COLUMNS {
            self.encode_column(position, column, &mut writer, &mut parents)?;
        }
        writer.put(PARENT_BITS, parents);
        writer.seal(self.payload_bits())
    }

    fn encode_column(
        &self,
        position: &Position,
        column: usize,
        writer: &mut PackedWriter<W>,
        parents: &mut u64,
    ) -> Option<()> {
        let state = root_column_state_for(
            &self.root.columns,
            &position.columns,
            column,
            MAX_HIDDEN,
            EMPTY_COLUMN,
            FIRST_BASE,
            W::ANY_EMPTY,
        )?;
        writer.put(W::COLUMN_BITS, state);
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
