//! Column-base encoding and decoding helpers for packed Scorpion-family layouts.

use super::super::position::Position;
use super::{
    ANY_EMPTY_CODE, ANY_EMPTY_FIRST_BASE, DECK, KING_ONLY_EMPTY, KING_ONLY_FIRST_KING,
    KING_ONLY_STOCK_BASE, Layout, MAX_HIDDEN,
};
use crate::solver_models::board::{SUITS, Unplaced, root_column_state_for};
use crate::solver_models::face::{Face, KING, RANKS};

impl<
    const ACTIVE_COLUMNS: usize,
    const HAS_STOCK: bool,
    const HAS_RESERVES: bool,
    const ANY_EMPTY: bool,
> Layout<ACTIVE_COLUMNS, HAS_STOCK, HAS_RESERVES, ANY_EMPTY>
{
    pub(super) fn column_state(&self, position: &Position, column: usize) -> Option<u64> {
        if ANY_EMPTY {
            return root_column_state_for(
                &self.root.columns,
                &position.columns,
                column,
                MAX_HIDDEN,
                ANY_EMPTY_CODE,
                ANY_EMPTY_FIRST_BASE,
                true,
            );
        }
        root_column_state_for(
            &self.root.columns,
            &position.columns,
            column,
            MAX_HIDDEN,
            KING_ONLY_EMPTY,
            KING_ONLY_FIRST_KING,
            false,
        )
        .or_else(|| self.stock_base_state(position, column))
    }

    fn stock_base_state(&self, position: &Position, column: usize) -> Option<u64> {
        let first = *position.columns.cards(column).first()?;
        let is_dealt_base =
            position.columns.hidden(column) == 0 && self.stock_for_column(column) == Some(first);
        is_dealt_base.then_some(KING_ONLY_STOCK_BASE)
    }

    pub(super) fn decode_column(
        &self,
        column: usize,
        state: u64,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        let (hidden, base) = self.column_start(column, state)?;
        for &card in self.root.columns.cards(column).get(..usize::from(hidden))? {
            unplaced.take(card)?;
        }
        position.columns.reset_with_hidden(column, hidden);
        if let Some(card) = base {
            position.columns.push(column, unplaced.take(card)?);
        }
        Some(())
    }

    fn column_start(&self, column: usize, state: u64) -> Option<(u8, Option<Face>)> {
        if ANY_EMPTY {
            return any_empty_start(&self.root, column, state);
        }
        if state == KING_ONLY_EMPTY {
            return Some((0, None));
        }
        if state == KING_ONLY_STOCK_BASE {
            return Some((0, Some(self.stock_for_column(column)?)));
        }
        king_only_start(&self.root, column, state)
    }
}

fn any_empty_start(root: &Position, column: usize, state: u64) -> Option<(u8, Option<Face>)> {
    if state == ANY_EMPTY_CODE {
        return Some((0, None));
    }
    if let Some(base) = state.checked_sub(ANY_EMPTY_FIRST_BASE) {
        let card = u8::try_from(base).ok()?;
        return (usize::from(card) < DECK).then_some((0, Some(card)));
    }
    hidden_start(root, column, state)
}

fn king_only_start(root: &Position, column: usize, state: u64) -> Option<(u8, Option<Face>)> {
    if let Some(base) = state.checked_sub(KING_ONLY_FIRST_KING) {
        let suit_idx = u8::try_from(base).ok()?;
        return (usize::from(suit_idx) < SUITS).then_some((0, Some(suit_idx * RANKS + KING)));
    }
    hidden_start(root, column, state)
}

fn hidden_start(root: &Position, column: usize, state: u64) -> Option<(u8, Option<Face>)> {
    let hidden = u8::try_from(state).ok()?;
    let first = *root.columns.cards(column).get(usize::from(hidden))?;
    (hidden <= root.columns.hidden(column)).then_some((hidden, Some(first)))
}
