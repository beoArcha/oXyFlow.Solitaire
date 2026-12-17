//! Decoding helpers for the FreeCell packed layout.

use super::super::position::{MAX_CELLS, Position};
use super::parents::decode_tails;
use super::tables::{FIRST_BASE, NON_ACE_FACE};
use super::{
    CELL_BITS, CELL_MASK, COLUMN_BITS, COLUMN_MASK, Code, EMPTY_CELL, EMPTY_COLUMN,
    FOUNDATION_BITS, Layout, SAME_SUIT_PARENT_BITS,
};
use crate::solver::board::{FULL_DECK_BITS, Unplaced};
use crate::solver::face::{Face, NONE};

impl<const ACTIVE_COLUMNS: usize, const ACTIVE_CELLS: usize, const PARENT_BITS: u32>
    Layout<ACTIVE_COLUMNS, ACTIVE_CELLS, PARENT_BITS>
{
    pub(super) fn decode(&self, packed: Code) -> Option<Position> {
        let mut reader = packed.open(Self::PAYLOAD_BITS)?;
        let mut unplaced = Unplaced(FULL_DECK_BITS);
        let mut position = self.root.clone();
        position
            .foundations
            .read_packed(&mut reader, &mut unplaced, FOUNDATION_BITS)?;
        let col_bits = reader.take(Self::COLUMNS_BITS);
        for column in 0..ACTIVE_COLUMNS {
            let state = (col_bits >> (column as u32 * COLUMN_BITS)) & COLUMN_MASK;
            self.read_column(column, state, &mut position, &mut unplaced)?;
        }
        let cell_bits = reader.take(Self::CELLS_BITS);
        decode_cells(ACTIVE_CELLS, cell_bits, &mut position.cells, &mut unplaced)?;
        let parents = if PARENT_BITS > 0 {
            reader.take(PARENT_BITS)
        } else {
            0
        };
        decode_tails::<ACTIVE_COLUMNS>(
            &mut position,
            &mut unplaced,
            parents,
            PARENT_BITS == SAME_SUIT_PARENT_BITS,
        )?;
        (unplaced.0 == 0).then_some(position)
    }

    #[inline]
    fn read_column(
        &self,
        column: usize,
        state: u64,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        if state == EMPTY_COLUMN {
            position.columns.reset_with_hidden(column, 0);
            return Some(());
        }
        if state < FIRST_BASE {
            let prefix = state as usize;
            if prefix > self.root.columns.len(column) {
                return None;
            }
            let mask = self.prefix_mask[column][prefix];
            if unplaced.0 & mask != mask {
                return None;
            }
            unplaced.0 &= !mask;
            return position.columns.set_len(column, prefix);
        }
        let base = *NON_ACE_FACE.get((state - FIRST_BASE) as usize)?;
        unplaced.take(base)?;
        position.columns.reset_with_hidden(column, 0);
        position.columns.push(column, base);
        Some(())
    }
}

fn decode_cells(
    active_cells: usize,
    cell_bits: u64,
    cells: &mut [Face; MAX_CELLS],
    unplaced: &mut Unplaced,
) -> Option<()> {
    *cells = [NONE; MAX_CELLS];
    for (index, slot) in cells[..active_cells].iter_mut().enumerate() {
        let value = (cell_bits >> (index as u32 * CELL_BITS)) & CELL_MASK;
        *slot = take_cell(value, unplaced)?;
    }
    Some(())
}

#[inline]
fn take_cell(value: u64, unplaced: &mut Unplaced) -> Option<Face> {
    if value == EMPTY_CELL {
        return Some(NONE);
    }
    let card = Face::try_from(value)
        .ok()
        .filter(|&c| c < EMPTY_CELL as Face)?;
    unplaced.take(card)
}
