//! Encoding helpers for the FreeCell packed layout.

use super::super::position::{COLUMN_CAPACITY, DECK, MAX_COLUMNS, Position};
use super::tables::{MAX_PREFIX, non_ace_code, prefix_len};
use super::{
    CELL_BITS, COLUMN_BITS, Code, EMPTY_CELL, FOUNDATION_BITS, FOUNDATION_MASK, FOUNDATIONS_BITS,
    Layout, SAME_SUIT_PARENT_BITS, Word,
};
use crate::solver::face::{Face, NONE};
use crate::solver::packed::Writer;

impl<const ACTIVE_COLUMNS: usize, const ACTIVE_CELLS: usize, const PARENT_BITS: u32>
    Layout<ACTIVE_COLUMNS, ACTIVE_CELLS, PARENT_BITS>
{
    pub(super) fn encode(&self, position: &Position) -> Option<Code> {
        if position.cells[ACTIVE_CELLS..]
            .iter()
            .any(|&card| card != NONE)
            || (ACTIVE_COLUMNS..MAX_COLUMNS).any(|column| !position.columns.is_empty(column))
        {
            return None;
        }
        let found_bits = encode_foundations(position)?;
        let (col_bits, parents) = self.encode_columns(position)?;
        let cell_bits = encode_cells(&position.cells[..ACTIVE_CELLS])?;
        let mut writer = Writer::<Word>::default();
        writer.put(FOUNDATIONS_BITS, found_bits);
        writer.put(Self::COLUMNS_BITS, col_bits);
        writer.put(Self::CELLS_BITS, cell_bits);
        if PARENT_BITS > 0 {
            writer.put(PARENT_BITS, parents);
        }
        writer.seal(Self::PAYLOAD_BITS)
    }

    fn encode_columns(&self, position: &Position) -> Option<(u64, u64)> {
        let mut col_bits = 0_u64;
        let mut parents = 0_u64;
        for column in 0..ACTIVE_COLUMNS {
            let cards = position.columns.cards(column);
            let len = cards.len();
            if len == 0 {
                continue;
            }
            let (state, fixed) = self.column_state(position.columns.raw(column), len, column)?;
            col_bits |= state << (column as u32 * COLUMN_BITS);
            if fixed < len {
                parents |= self.tail_parents(&cards[fixed - 1..])?;
            }
        }
        Some((col_bits, parents))
    }

    #[inline]
    fn column_state(
        &self,
        col: &[Face; COLUMN_CAPACITY],
        len: usize,
        column: usize,
    ) -> Option<(u64, usize)> {
        let prefix = prefix_len(
            col,
            len,
            self.root.columns.raw(column),
            self.root.columns.len(column),
            self.root_head[column],
            PARENT_BITS == SAME_SUIT_PARENT_BITS,
        );
        if prefix > 0 {
            return (prefix <= MAX_PREFIX).then_some((prefix as u64, prefix));
        }
        Some((non_ace_code(col[0])?, 1))
    }
}

fn encode_foundations(position: &Position) -> Option<u64> {
    let mut found_bits = 0_u64;
    for (suit, &height) in position.foundations.heights().iter().enumerate() {
        if u64::from(height) > FOUNDATION_MASK {
            return None;
        }
        found_bits |= u64::from(height) << (suit as u32 * FOUNDATION_BITS);
    }
    Some(found_bits)
}

fn encode_cells(cells: &[Face]) -> Option<u64> {
    let mut cell_bits = 0_u64;
    for (index, &card) in cells.iter().enumerate() {
        cell_bits |= cell_code(card)? << (index as u32 * CELL_BITS);
    }
    Some(cell_bits)
}

#[inline]
fn cell_code(card: Face) -> Option<u64> {
    if card == NONE {
        Some(EMPTY_CELL)
    } else if card < DECK {
        Some(u64::from(card))
    } else {
        None
    }
}
