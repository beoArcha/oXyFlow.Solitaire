use super::super::position::{COLUMNS, Position, TALON_CAPACITY};
use super::{
    CURSOR_BITS, EMPTY_COLUMN, FIRST_BASE, FOUNDATION_BITS, KlondikeWord, Layout, PARENT_BITS,
    PASSES_BITS, TALON_BITS, in_second_pair, parent_bit,
};
use crate::solver_models::board::{
    BLACK_SUITS, FULL_DECK_BITS, RED_SUITS, Talon, Unplaced, read_root_columns_for,
};
use crate::solver_models::face::{Face, NONE, RANKS, is_red, rank};
use crate::solver_models::packed::{Packed, Reader};

/// The unplaced card that lies on `parent`, if there is one.
fn child_of(parent: Face, parents: u64, unplaced: &Unplaced) -> Option<Face> {
    let child_rank = rank(parent).checked_sub(1)?;
    let suits = if is_red(parent) {
        BLACK_SUITS
    } else {
        RED_SUITS
    };
    suits
        .into_iter()
        .map(|suit| suit * RANKS + child_rank)
        .find(|&child| {
            unplaced.has(child)
                && parent_bit(child).is_some_and(|bit| parents >> bit & 1 == in_second_pair(parent))
        })
}

impl<W: KlondikeWord> Layout<W> {
    pub(in crate::solver_models::klondike) fn decode(&self, packed: Packed<W>) -> Option<Position> {
        let mut reader = packed.open(self.payload_bits())?;
        let mut unplaced = Unplaced(FULL_DECK_BITS);
        let mut position = self.root.clone();
        position
            .foundations
            .read_packed(&mut reader, &mut unplaced, FOUNDATION_BITS)?;
        position.talon = self.read_talon(&mut reader, &mut unplaced)?;
        self.read_passes(&mut reader, &mut position)?;
        read_root_columns_for(
            &self.root.columns,
            &mut position.columns,
            &mut reader,
            &mut unplaced,
            W::COLUMN_BITS,
            EMPTY_COLUMN,
            FIRST_BASE,
            W::ANY_EMPTY,
        )?;
        let parents = reader.take(PARENT_BITS);
        Self::rebuild_columns(&mut position, parents, &mut unplaced)?;
        (unplaced.0 == 0).then_some(position)
    }

    fn read_passes(&self, reader: &mut Reader<W>, position: &mut Position) -> Option<()> {
        let Some(max) = self.root.talon.recycles_left() else {
            return Some(());
        };
        let left = u8::try_from(reader.take(PASSES_BITS)).ok()?;
        (left <= max).then(|| position.talon.set_recycles_left(Some(left)))
    }

    fn rebuild_columns(
        position: &mut Position,
        parents: u64,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        for column in 0..COLUMNS {
            while let Some(card) = position
                .columns
                .top(column)
                .and_then(|top| child_of(top, parents, unplaced))
            {
                position.columns.push(column, unplaced.take(card)?);
            }
        }
        Some(())
    }

    fn read_talon(
        &self,
        reader: &mut Reader<W>,
        unplaced: &mut Unplaced,
    ) -> Option<Talon<TALON_CAPACITY>> {
        let set = reader.take(TALON_BITS);
        let drawn = usize::try_from(reader.take(CURSOR_BITS)).ok()?;
        let mut cards = [NONE; TALON_CAPACITY];
        let mut count = 0;
        for at in (0..TALON_CAPACITY).filter(|at| set >> at & 1 == 1) {
            cards[count] = unplaced.take(self.talon[at])?;
            count += 1;
        }
        Talon::from_order(&cards[..count], drawn)
    }
}
