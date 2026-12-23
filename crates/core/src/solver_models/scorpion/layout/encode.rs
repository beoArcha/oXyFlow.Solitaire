//! Encoding a Scorpion-family position into its root-relative 128-bit packed word.

use super::super::position::{MAX_RESERVES, MAX_STOCK, Position};
use super::{
    Code, DECK, Layout, NO_STOCK_BELOW, PARENT_BITS, RESERVES_BITS, STOCK_BELOW_BITS,
    STOCK_FLAG_BITS, SUITS_BITS, Word, non_king_bit,
};
use crate::solver_models::face::NONE;
use crate::solver_models::packed::Writer;

impl<
    const ACTIVE_COLUMNS: usize,
    const HAS_STOCK: bool,
    const HAS_RESERVES: bool,
    const ANY_EMPTY: bool,
> Layout<ACTIVE_COLUMNS, HAS_STOCK, HAS_RESERVES, ANY_EMPTY>
{
    pub(super) fn encode(&self, position: &Position) -> Option<Code> {
        if position.rules() != self.root.rules() {
            return None;
        }
        let mut writer = Writer::<Word>::default();
        writer.put(SUITS_BITS, u64::from(position.collected_mask));
        self.write_stock_flag(&mut writer, position)?;
        self.write_reserves(&mut writer, position)?;
        self.write_columns(&mut writer, position)?;
        self.write_links(&mut writer, position)?;
        writer.seal(Self::PAYLOAD_BITS)
    }

    fn write_stock_flag(&self, writer: &mut Writer<Word>, position: &Position) -> Option<()> {
        if !HAS_STOCK {
            return (position.stock_len == 0).then_some(());
        }
        let dealt = if position.stock_len == 0 {
            1_u64
        } else if position.stock_len == self.root.stock_len {
            0_u64
        } else {
            return None;
        };
        writer.put(STOCK_FLAG_BITS, dealt);
        Some(())
    }

    fn write_reserves(&self, writer: &mut Writer<Word>, position: &Position) -> Option<()> {
        if !HAS_RESERVES {
            return Some(());
        }
        let mut mask = 0_u64;
        for slot in 0..MAX_RESERVES {
            mask |= self.reserve_bit(position, slot)?;
        }
        writer.put(RESERVES_BITS, mask);
        Some(())
    }

    fn reserve_bit(&self, position: &Position, slot: usize) -> Option<u64> {
        let card = position.reserves[slot];
        if card == NONE {
            return Some(0);
        }
        (card == self.root.reserves[slot]).then_some(1_u64 << slot)
    }

    fn write_columns(&self, writer: &mut Writer<Word>, position: &Position) -> Option<()> {
        for column in 0..ACTIVE_COLUMNS {
            writer.put(Self::COLUMN_BITS, self.column_state(position, column)?);
        }
        Some(())
    }

    fn write_links(&self, writer: &mut Writer<Word>, position: &Position) -> Option<()> {
        let mut stock_below = [NO_STOCK_BELOW; MAX_STOCK];
        let mut parents = 0_u64;
        for column in 0..ACTIVE_COLUMNS {
            for pair in position.columns.face_up(column).windows(2) {
                self.record_pair(pair[0], pair[1], &mut stock_below, &mut parents)?;
            }
        }
        if HAS_STOCK {
            for below in stock_below {
                writer.put(STOCK_BELOW_BITS, below);
            }
        }
        writer.put(PARENT_BITS, parents);
        Some(())
    }

    fn record_pair(
        &self,
        below: u8,
        above: u8,
        stock_below: &mut [u64; MAX_STOCK],
        parents: &mut u64,
    ) -> Option<()> {
        if let Some(slot) = self.stock_index(above) {
            return (usize::from(below) < DECK).then(|| {
                stock_below[slot] = u64::from(below);
            });
        }
        if below == self.below[usize::from(above)] {
            return Some(());
        }
        let bit = non_king_bit(above)?;
        (below == above + 1).then(|| {
            *parents |= 1_u64 << bit;
        })
    }
}
