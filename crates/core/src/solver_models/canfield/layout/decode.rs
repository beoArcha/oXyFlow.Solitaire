use super::super::position::{COLUMNS, Position, TALON_CAPACITY};
use super::{
    COLUMN_BITS, CROSSING_BITS, CURSOR_BITS, Code, EMPTY_COLUMN, FOUNDATION_BITS, Layout,
    PAYLOAD_BITS, RESERVE_BITS, TALON_BITS, Word, crossing_bit, in_second_half,
};
use crate::rules::next_rank_down_wrap;
use crate::solver_models::board::{BLACK_SUITS, FULL_DECK_BITS, RED_SUITS, Talon, Unplaced};
use crate::solver_models::face::{Face, NONE, RANKS, is_red, rank};
use crate::solver_models::packed::Reader;

/// The card that lies on `parent` when it is in a column, and not at the bottom of one.
fn child_of(parent: Face, crossed: u64) -> Face {
    let [first, second] = if is_red(parent) {
        BLACK_SUITS
    } else {
        RED_SUITS
    };
    let child_rank = next_rank_down_wrap(rank(parent));
    let crosswise = crossed & crossing_bit(first * RANKS + child_rank) != 0;
    let suit = if in_second_half(parent) == crosswise {
        first
    } else {
        second
    };
    suit * RANKS + child_rank
}

impl Layout {
    pub(super) fn decode(&self, code: Code) -> Option<Position> {
        let mut reader = code.open(PAYLOAD_BITS)?;
        let mut unplaced = Unplaced(FULL_DECK_BITS);
        let mut position = self.root.clone();
        position
            .foundations
            .read_packed(&mut reader, &mut unplaced, FOUNDATION_BITS)?;
        self.read_reserve(&mut reader, &mut unplaced, &mut position)?;
        position.talon = self.read_talon(&mut reader, &mut unplaced)?;
        read_bottom_cards(&mut reader, &mut unplaced, &mut position)?;
        let crossed = reader.take(CROSSING_BITS);
        for column in 0..COLUMNS {
            grow_column(&mut position, column, crossed, &mut unplaced);
        }
        (unplaced.0 == 0).then_some(position)
    }

    fn read_reserve(
        &self,
        reader: &mut Reader<Word>,
        unplaced: &mut Unplaced,
        position: &mut Position,
    ) -> Option<()> {
        position.reserve_len = u8::try_from(reader.take(RESERVE_BITS)).ok()?;
        for &card in self
            .root
            .reserve()
            .get(..usize::from(position.reserve_len))?
        {
            unplaced.take(card)?;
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

fn read_bottom_cards(
    reader: &mut Reader<Word>,
    unplaced: &mut Unplaced,
    position: &mut Position,
) -> Option<()> {
    for column in 0..COLUMNS {
        position.columns.reset_with_hidden(column, 0);
        let bottom = reader.take(COLUMN_BITS);
        if bottom != EMPTY_COLUMN {
            let card = unplaced.take(u8::try_from(bottom).ok()?)?;
            position.columns.push(column, card);
        }
    }
    Some(())
}

/// Puts back every card that lies on the bottom card of `column`; the bottom cards of all columns
/// must have their places already.
fn grow_column(position: &mut Position, column: usize, crossed: u64, unplaced: &mut Unplaced) {
    while let Some(card) = position
        .columns
        .top(column)
        .and_then(|top| unplaced.take(child_of(top, crossed)))
    {
        position.columns.push(column, card);
    }
}
