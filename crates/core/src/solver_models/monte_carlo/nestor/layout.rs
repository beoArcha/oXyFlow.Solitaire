//! 29-bit `StateCodec` layout for Nestor.

use super::position::{COLUMNS, FREE_CARDS, HEIGHT_BITS, KEY_BITS, Position, RESERVE_ROW_BIT};
use crate::solver_models::search::StateCodec;

pub(super) struct Layout {
    root: Position,
}

impl Layout {
    pub(super) fn of(root: &Position) -> Option<Self> {
        Some(Self { root: root.clone() })
    }
}

impl StateCodec<Position> for Layout {
    type Code = u32;

    fn encode(&self, position: &Position) -> Option<u32> {
        (position.reserve_row == self.root.reserve_row).then(|| position.key())
    }

    fn decode(&self, code: &u32) -> Option<Position> {
        let option = u32::from(self.root.reserve_row) << RESERVE_ROW_BIT;
        let code = *code ^ option;
        if code >> KEY_BITS != 0 {
            return None;
        }
        let free_mask = (code & ((1u32 << FREE_CARDS) - 1)) as u8;
        if free_mask & !self.root.free_mask != 0 {
            return None;
        }
        let mut rem = code >> FREE_CARDS;
        let mut heights = [0u8; COLUMNS];
        for col in (0..COLUMNS).rev() {
            let h = (rem & ((1u32 << HEIGHT_BITS) - 1)) as u8;
            if h > self.root.heights[col] {
                return None;
            }
            heights[col] = h;
            rem >>= HEIGHT_BITS;
        }
        Some(Position {
            reserve_row: self.root.reserve_row,
            columns: self.root.columns,
            heights,
            free: self.root.free,
            free_mask,
        })
    }
}
