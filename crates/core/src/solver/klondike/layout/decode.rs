use super::super::position::{COLUMNS, Position, TALON_CAPACITY};
use super::{
    COLUMN_BITS, CURSOR_BITS, Code, EMPTY_COLUMN, FIRST_KING, FOUNDATION_BITS, Layout, PARENT_BITS,
    PAYLOAD_BITS, TALON_BITS, Word, in_second_pair, parent_bit,
};
use crate::solver::board::{
    BLACK_SUITS, FULL_DECK_BITS, RED_SUITS, Talon, Unplaced, read_root_columns,
};
use crate::solver::face::{Face, NONE, RANKS, is_red, rank};
use crate::solver::packed::Reader;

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

impl Layout {
    pub(in crate::solver::klondike) fn decode(&self, packed: Code) -> Option<Position> {
        let mut reader = packed.open(PAYLOAD_BITS)?;
        let mut unplaced = Unplaced(FULL_DECK_BITS);
        let mut position = self.root.clone();
        position
            .foundations
            .read_packed(&mut reader, &mut unplaced, FOUNDATION_BITS)?;
        position.talon = self.read_talon(&mut reader, &mut unplaced)?;
        read_root_columns(
            &self.root.columns,
            &mut position.columns,
            &mut reader,
            &mut unplaced,
            COLUMN_BITS,
            EMPTY_COLUMN,
            FIRST_KING,
        )?;
        let parents = reader.take(PARENT_BITS);
        Self::rebuild_columns(&mut position, parents, &mut unplaced)?;
        (unplaced.0 == 0).then_some(position)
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
        reader: &mut Reader<Word>,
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
