//! Reconstructing face-up card chains from root-relative parent bits and dealt-stock base links.

use super::super::position::{COLUMN_CAPACITY, MAX_STOCK, Position};
use super::{DECK, Layout, NO_STOCK_BELOW, STOCK_BELOW_BITS, Word, non_king_bit};
use crate::solver_models::board::Unplaced;
use crate::solver_models::face::{Face, NONE, rank};
use crate::solver_models::packed::Reader;

impl<
    const ACTIVE_COLUMNS: usize,
    const HAS_STOCK: bool,
    const HAS_RESERVES: bool,
    const ANY_EMPTY: bool,
> Layout<ACTIVE_COLUMNS, HAS_STOCK, HAS_RESERVES, ANY_EMPTY>
{
    pub(super) fn decode_stock_below(
        &self,
        reader: &mut Reader<Word>,
        stock_len: u8,
    ) -> Option<[Face; MAX_STOCK]> {
        let mut below = [NONE; MAX_STOCK];
        if !HAS_STOCK {
            return Some(below);
        }
        for (slot, target) in below.iter_mut().enumerate() {
            *target = self.decode_stock_below_slot(reader, stock_len, slot)?;
        }
        Some(below)
    }

    fn decode_stock_below_slot(
        &self,
        reader: &mut Reader<Word>,
        stock_len: u8,
        slot: usize,
    ) -> Option<Face> {
        let value = reader.take(STOCK_BELOW_BITS);
        if value == NO_STOCK_BELOW {
            return Some(NONE);
        }
        let valid =
            stock_len == 0 && slot < usize::from(self.root.stock_len) && value < DECK as u64;
        valid.then(|| u8::try_from(value).ok()).flatten()
    }

    pub(super) fn fill_columns(
        &self,
        position: &mut Position,
        unplaced: &mut Unplaced,
        stock_below: [Face; MAX_STOCK],
        parents: u64,
    ) -> Option<()> {
        for column in 0..ACTIVE_COLUMNS {
            self.fill_column(column, position, unplaced, stock_below, parents)?;
        }
        Some(())
    }

    fn fill_column(
        &self,
        column: usize,
        position: &mut Position,
        unplaced: &mut Unplaced,
        stock_below: [Face; MAX_STOCK],
        parents: u64,
    ) -> Option<()> {
        while let Some(card) = position
            .columns
            .top(column)
            .and_then(|top| self.child_of(top, stock_below, parents, unplaced))
        {
            if position.columns.len(column) >= COLUMN_CAPACITY {
                return None;
            }
            position.columns.push(column, unplaced.take(card)?);
        }
        Some(())
    }

    fn child_of(
        &self,
        top: Face,
        stock_below: [Face; MAX_STOCK],
        parents: u64,
        unplaced: &Unplaced,
    ) -> Option<Face> {
        self.stock_child_of(top, stock_below, unplaced)
            .or_else(|| self.root_child_of(top, parents, unplaced))
            .or_else(|| self.build_child_of(top, parents, unplaced))
    }

    fn stock_child_of(
        &self,
        top: Face,
        stock_below: [Face; MAX_STOCK],
        unplaced: &Unplaced,
    ) -> Option<Face> {
        if !HAS_STOCK {
            return None;
        }
        let len = usize::from(self.root.stock_len);
        (0..len)
            .find(|&slot| stock_below[slot] == top && unplaced.has(self.root.stock[slot]))
            .map(|slot| self.root.stock[slot])
    }

    fn root_child_of(&self, top: Face, parents: u64, unplaced: &Unplaced) -> Option<Face> {
        let card = self.above[usize::from(top)];
        let keeps_root = card != NONE
            && !self.is_stock_card(card)
            && unplaced.has(card)
            && non_king_bit(card).is_none_or(|bit| (parents >> bit) & 1 == 0);
        keeps_root.then_some(card)
    }

    fn build_child_of(&self, top: Face, parents: u64, unplaced: &Unplaced) -> Option<Face> {
        if rank(top) == 0 {
            return None;
        }
        let card = top - 1;
        let bit = non_king_bit(card)?;
        let built = !self.is_stock_card(card) && unplaced.has(card) && (parents >> bit) & 1 == 1;
        built.then_some(card)
    }
}
