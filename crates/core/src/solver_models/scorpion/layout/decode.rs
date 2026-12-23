//! Decoding a root-relative 128-bit packed Scorpion-family word back into a [`Position`].

use super::super::position::{MAX_RESERVES, Position};
use super::{Code, Layout, PARENT_BITS, RESERVES_BITS, STOCK_FLAG_BITS, Word};
use crate::solver_models::board::{FULL_DECK_BITS, Unplaced};
use crate::solver_models::face::{Face, NONE};
use crate::solver_models::packed::Reader;

impl<
    const ACTIVE_COLUMNS: usize,
    const HAS_STOCK: bool,
    const HAS_RESERVES: bool,
    const ANY_EMPTY: bool,
> Layout<ACTIVE_COLUMNS, HAS_STOCK, HAS_RESERVES, ANY_EMPTY>
{
    pub(super) fn decode(&self, code: Code) -> Option<Position> {
        let mut reader = code.open(Self::PAYLOAD_BITS)?;
        let mut unplaced = Unplaced(FULL_DECK_BITS);
        let mut position = self.root.clone();
        self.decode_prefix(&mut reader, &mut position, &mut unplaced)?;
        let stock_below = self.decode_stock_below(&mut reader, position.stock_len)?;
        let parents = reader.take(PARENT_BITS);
        self.fill_columns(&mut position, &mut unplaced, stock_below, parents)?;
        (unplaced.0 == 0).then_some(position)
    }

    fn decode_prefix(
        &self,
        reader: &mut Reader<Word>,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        super::decode_collected(reader, position, unplaced)?;
        self.decode_stock(reader, position, unplaced)?;
        self.decode_reserves(reader, position, unplaced)?;
        for column in 0..ACTIVE_COLUMNS {
            let state = reader.take(Self::COLUMN_BITS);
            self.decode_column(column, state, position, unplaced)?;
        }
        Some(())
    }

    fn decode_stock(
        &self,
        reader: &mut Reader<Word>,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        if !HAS_STOCK {
            return Some(());
        }
        if reader.take(STOCK_FLAG_BITS) == 1 {
            position.stock_len = 0;
            return Some(());
        }
        if self.root.stock_len == 0 {
            return None;
        }
        position.stock_len = self.root.stock_len;
        for &card in &self.root.stock[..usize::from(self.root.stock_len)] {
            unplaced.take(card)?;
        }
        Some(())
    }

    fn decode_reserves(
        &self,
        reader: &mut Reader<Word>,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        if !HAS_RESERVES {
            return Some(());
        }
        let mask = reader.take(RESERVES_BITS);
        for slot in 0..MAX_RESERVES {
            position.reserves[slot] = self.decode_reserve_slot(mask, slot, unplaced)?;
        }
        Some(())
    }

    fn decode_reserve_slot(&self, mask: u64, slot: usize, unplaced: &mut Unplaced) -> Option<Face> {
        if (mask >> slot) & 1 == 0 {
            return Some(NONE);
        }
        let card = self.root.reserves[slot];
        (card != NONE).then(|| unplaced.take(card)).flatten()
    }
}
