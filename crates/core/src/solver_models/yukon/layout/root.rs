//! Shared root-relative tables and prefix encoding/decoding for Yukon packed layouts.

use super::talon::collect_talon_order;
use crate::solver_models::board::{
    FULL_DECK_BITS, SUITS, Unplaced, read_root_columns, root_column_state,
};
use crate::solver_models::face::{Face, NONE};
use crate::solver_models::packed::{Reader, Word, Writer};
use crate::solver_models::yukon::position::{COLUMNS, Position, TALON_CAPACITY};
use crate::variant::SINGLE_DECK_SIZE;

pub(super) const DECK: usize = SINGLE_DECK_SIZE as usize;
pub(super) const FOUNDATION_BITS: u32 = 4;
pub(super) const COLUMN_BITS: u32 = 4;
pub(super) const WASTE_MASK_BITS: u32 = 24;
pub(super) const STOCK_LEN_BITS: u32 = 5;
pub(super) const TALON_BITS: u32 = WASTE_MASK_BITS + STOCK_LEN_BITS;
pub(super) const BASE_BITS: u32 = SUITS as u32 * FOUNDATION_BITS + COLUMNS as u32 * COLUMN_BITS;

const MAX_HIDDEN: u8 = 6;
const EMPTY_COLUMN: u64 = 7;
const FIRST_KING: u64 = 8;

/// Root-relative tables shared by the 128-bit and 192-bit Yukon codecs.
pub(super) struct RootData {
    pub(super) root: Position,
    pub(super) below: [Face; DECK],
    pub(super) above: [Face; DECK],
    pub(super) talon_order: [Face; TALON_CAPACITY],
    pub(super) talon_len: usize,
}

impl RootData {
    pub(super) fn from_root(root: &Position, has_talon: bool) -> Option<Self> {
        if !has_talon && !root.talon.is_empty() {
            return None;
        }
        let (below, above) = collect_column_links(root)?;
        let (talon_order, talon_len) = collect_talon_order(root)?;
        Some(Self {
            root: root.clone(),
            below,
            above,
            talon_order,
            talon_len,
        })
    }

    pub(super) fn write_prefix<W: Word>(
        &self,
        writer: &mut Writer<W>,
        position: &Position,
        has_talon: bool,
    ) -> Option<()> {
        if position.build() != self.root.build() {
            return None;
        }
        for height in position.foundations.heights() {
            writer.put(FOUNDATION_BITS, u64::from(height));
        }
        if has_talon {
            let (waste_mask, stock_len) = self.encode_talon(position)?;
            writer.put(WASTE_MASK_BITS, waste_mask);
            writer.put(STOCK_LEN_BITS, stock_len);
        } else if !position.talon.is_empty() {
            return None;
        }
        for column in 0..COLUMNS {
            let state = root_column_state(
                &self.root.columns,
                &position.columns,
                column,
                MAX_HIDDEN,
                EMPTY_COLUMN,
                FIRST_KING,
            )?;
            writer.put(COLUMN_BITS, state);
        }
        Some(())
    }

    pub(super) fn decode_prefix<W: Word>(
        &self,
        reader: &mut Reader<W>,
        has_talon: bool,
    ) -> Option<(Position, Unplaced)> {
        let mut unplaced = Unplaced(FULL_DECK_BITS);
        let mut position = self.root.clone();
        position
            .foundations
            .read_packed(reader, &mut unplaced, FOUNDATION_BITS)?;
        if has_talon {
            let waste_mask = reader.take(WASTE_MASK_BITS);
            let stock_len = reader.take(STOCK_LEN_BITS);
            self.decode_talon(waste_mask, stock_len, &mut position, &mut unplaced)?;
        }
        read_root_columns(
            &self.root.columns,
            &mut position.columns,
            reader,
            &mut unplaced,
            COLUMN_BITS,
            EMPTY_COLUMN,
            FIRST_KING,
        )?;
        Some((position, unplaced))
    }
}

fn collect_column_links(root: &Position) -> Option<([Face; DECK], [Face; DECK])> {
    let mut below = [NONE; DECK];
    let mut above = [NONE; DECK];
    for column in 0..COLUMNS {
        for pair in root.columns.cards(column).windows(2) {
            let (under, over) = (usize::from(pair[0]), usize::from(pair[1]));
            if under >= DECK || over >= DECK {
                return None;
            }
            below[over] = pair[0];
            above[under] = pair[1];
        }
    }
    Some((below, above))
}

pub(super) fn fill_columns(
    position: &mut Position,
    unplaced: &mut Unplaced,
    next: impl Fn(Face, &Unplaced) -> Option<Face>,
) -> Option<()> {
    for column in 0..COLUMNS {
        while let Some(card) = position
            .columns
            .top(column)
            .and_then(|top| next(top, unplaced))
        {
            position.columns.push(column, unplaced.take(card)?);
        }
    }
    (unplaced.0 == 0).then_some(())
}
