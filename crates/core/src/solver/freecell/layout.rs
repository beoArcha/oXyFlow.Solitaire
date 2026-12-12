//! A FreeCell position in 192 bits (`[u64; 3]`), relative to the root of the search.
//!
//! | Field | Bits | Value |
//! |---|---|---|
//! | foundations | 4 × 4 | cards home, per suit |
//! | columns | `ACTIVE_COLUMNS` × 6 | 0: empty; 1-15: untouched prefix of `root[c]`; 16-63: emptied column with non-ace base card |
//! | cells | `ACTIVE_CELLS` × 6 | 0-51: card face; 52: empty |
//! | parents | `PARENT_BITS` | alternating: 11 × 4 (ranks 2..Q), 1 for hearts/spades parent, 0 for diamonds/clubs |
//! | check | remaining | see `packed.rs` (60 bits for 4-cell classic FreeCell) |
//!
//! Const-parameterizing `ACTIVE_COLUMNS` (8 or 10), `ACTIVE_CELLS` (1..=4 or 8) and `PARENT_BITS`
//! (44 alternating, 0 same-suit) keeps the layout open to every FreeCell-family variant without
//! runtime offset overhead.

mod tables;
#[cfg(test)]
mod tests;

use super::position::{COLUMN_CAPACITY, DECK, MAX_CELLS, MAX_COLUMNS, Position, SUITS};
use crate::game::FreeCellRules;
use crate::solver::face::{Face, NONE, RANKS};
use crate::solver::packed::{Packed, Writer};
use crate::solver::search::StateCodec;
use tables::{
    CHILDREN, FIRST_BASE, FIRST_OF_SECOND_PAIR, MAX_PREFIX, NON_ACE_FACE, build_prefix_masks,
    child_of, child_of_same_suit, col_head_u64, fits_tail_for, non_ace_code, prefix_len,
};

pub(super) type Word = [u64; 3];
pub(super) type Code = Packed<Word>;
#[cfg(test)]
pub(super) type ClassicLayout = Layout<8, 4, ALTERNATING_PARENT_BITS>;

const FOUNDATION_BITS: u32 = 4;
const FOUNDATIONS_BITS: u32 = SUITS as u32 * FOUNDATION_BITS;
const COLUMN_BITS: u32 = 6;
const CELL_BITS: u32 = 6;
const ALTERNATING_PARENT_BITS: u32 = 44;
const SAME_SUIT_PARENT_BITS: u32 = 0;

const FOUNDATION_MASK: u64 = (1 << FOUNDATION_BITS) - 1;
const COLUMN_MASK: u64 = (1 << COLUMN_BITS) - 1;
const CELL_MASK: u64 = (1 << CELL_BITS) - 1;
const FULL_DECK_MASK: u64 = (1_u64 << DECK) - 1;

const EMPTY_CELL: u64 = DECK as u64;
const EMPTY_COLUMN: u64 = 0;

/// The root that packed FreeCell positions refer to, parameterized by active columns, active
/// cells and parent bits.
pub(super) struct Layout<
    const ACTIVE_COLUMNS: usize,
    const ACTIVE_CELLS: usize,
    const PARENT_BITS: u32,
> {
    root: Position,
    root_head: [u64; MAX_COLUMNS],
    prefix_mask: [[u64; MAX_PREFIX + 1]; MAX_COLUMNS],
}

impl<const ACTIVE_COLUMNS: usize, const ACTIVE_CELLS: usize, const PARENT_BITS: u32>
    Layout<ACTIVE_COLUMNS, ACTIVE_CELLS, PARENT_BITS>
{
    pub(super) const COLUMNS_BITS: u32 = ACTIVE_COLUMNS as u32 * COLUMN_BITS;
    pub(super) const CELLS_BITS: u32 = ACTIVE_CELLS as u32 * CELL_BITS;
    pub(super) const PAYLOAD_BITS: u32 =
        FOUNDATIONS_BITS + Self::COLUMNS_BITS + Self::CELLS_BITS + PARENT_BITS;

    /// The layout for the search from `root`, or `None` when `root` does not match this layout's
    /// column count, cell count or parent mode, or does not round-trip unchanged.
    pub(super) fn of(root: &Position) -> Option<Self> {
        let rules_fit = match root.rules {
            FreeCellRules::Classic => PARENT_BITS == ALTERNATING_PARENT_BITS,
            FreeCellRules::BakersGame | FreeCellRules::EightOff | FreeCellRules::SeahavenTowers => {
                PARENT_BITS == SAME_SUIT_PARENT_BITS
            }
        };
        if !rules_fit || root.column_count != ACTIVE_COLUMNS || root.cell_count != ACTIVE_CELLS {
            return None;
        }
        let root_head = std::array::from_fn(|column| col_head_u64(&root.cols[column]));
        let layout = Self {
            root: root.clone(),
            root_head,
            prefix_mask: build_prefix_masks(root)?,
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }

    pub(super) fn encode(&self, position: &Position) -> Option<Code> {
        if position.cells[ACTIVE_CELLS..]
            .iter()
            .any(|&card| card != NONE)
            || position.len[ACTIVE_COLUMNS..].iter().any(|&len| len != 0)
        {
            return None;
        }
        let mut found_bits = 0_u64;
        for (suit, &height) in position.found.iter().enumerate() {
            if u64::from(height) > FOUNDATION_MASK {
                return None;
            }
            found_bits |= u64::from(height) << (suit as u32 * FOUNDATION_BITS);
        }
        let mut col_bits = 0_u64;
        let mut parents = 0_u64;
        for column in 0..ACTIVE_COLUMNS {
            let len = position.len[column];
            if len == 0 {
                continue;
            }
            let (state, fixed) = self.column_state(&position.cols[column], len, column)?;
            col_bits |= state << (column as u32 * COLUMN_BITS);
            if fixed < len {
                parents |= self.tail_parents(&position.cols[column][fixed - 1..len])?;
            }
        }
        let mut cell_bits = 0_u64;
        for (index, &card) in position.cells[..ACTIVE_CELLS].iter().enumerate() {
            cell_bits |= cell_code(card)? << (index as u32 * CELL_BITS);
        }
        let mut writer = Writer::<Word>::default();
        writer.put(FOUNDATIONS_BITS, found_bits);
        writer.put(Self::COLUMNS_BITS, col_bits);
        writer.put(Self::CELLS_BITS, cell_bits);
        if PARENT_BITS > 0 {
            writer.put(PARENT_BITS, parents);
        }
        writer.seal(Self::PAYLOAD_BITS)
    }

    #[inline]
    fn tail_parents(&self, tail: &[Face]) -> Option<u64> {
        if PARENT_BITS == SAME_SUIT_PARENT_BITS {
            return tail
                .windows(2)
                .all(|pair| fits_tail_for(true, pair[0], pair[1]))
                .then_some(0);
        }
        let mut parents = 0_u64;
        for pair in tail.windows(2) {
            let children = *CHILDREN.get(usize::from(pair[0]))?;
            let bit = if children.first == NONE {
                return None;
            } else if pair[1] == children.first {
                children.first_bit
            } else if pair[1] == children.second {
                children.second_bit
            } else {
                return None;
            };
            parents |= u64::from(pair[0] >= FIRST_OF_SECOND_PAIR) << bit;
        }
        Some(parents)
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
            &self.root.cols[column],
            self.root.len[column],
            self.root_head[column],
            PARENT_BITS == SAME_SUIT_PARENT_BITS,
        );
        if prefix > 0 {
            return (prefix <= MAX_PREFIX).then_some((prefix as u64, prefix));
        }
        Some((non_ace_code(col[0])?, 1))
    }

    pub(super) fn decode(&self, packed: Code) -> Option<Position> {
        let mut reader = packed.open(Self::PAYLOAD_BITS)?;
        let mut unplaced = FULL_DECK_MASK;
        let mut position = self.root.clone();
        let found_bits = reader.take(FOUNDATIONS_BITS);
        for suit in 0..SUITS {
            let height = ((found_bits >> (suit as u32 * FOUNDATION_BITS)) & FOUNDATION_MASK) as u8;
            if height > RANKS {
                return None;
            }
            position.found[suit] = height;
            let mask = ((1_u64 << height) - 1) << (suit as u32 * u32::from(RANKS));
            unplaced &= !mask;
        }
        let col_bits = reader.take(Self::COLUMNS_BITS);
        position.len[ACTIVE_COLUMNS..].fill(0);
        for column in 0..ACTIVE_COLUMNS {
            let state = (col_bits >> (column as u32 * COLUMN_BITS)) & COLUMN_MASK;
            self.read_column(column, state, &mut position, &mut unplaced)?;
        }
        let cell_bits = reader.take(Self::CELLS_BITS);
        position.cells = [NONE; MAX_CELLS];
        for index in 0..ACTIVE_CELLS {
            let value = (cell_bits >> (index as u32 * CELL_BITS)) & CELL_MASK;
            position.cells[index] = take_cell(value, &mut unplaced)?;
        }
        let parents = if PARENT_BITS > 0 {
            reader.take(PARENT_BITS)
        } else {
            0
        };
        for column in 0..ACTIVE_COLUMNS {
            if unplaced == 0 {
                break;
            }
            let mut len = position.len[column];
            if len == 0 {
                continue;
            }
            let mut top = position.cols[column][len - 1];
            while let Some(card) = if PARENT_BITS == SAME_SUIT_PARENT_BITS {
                child_of_same_suit(top, unplaced)
            } else {
                child_of(top, parents, unplaced)
            } {
                if len >= COLUMN_CAPACITY {
                    return None;
                }
                unplaced &= !(1_u64 << card);
                position.cols[column][len] = card;
                len += 1;
                top = card;
            }
            position.len[column] = len;
        }
        (unplaced == 0).then_some(position)
    }

    #[inline]
    fn read_column(
        &self,
        column: usize,
        state: u64,
        position: &mut Position,
        unplaced: &mut u64,
    ) -> Option<()> {
        if state == EMPTY_COLUMN {
            position.len[column] = 0;
            return Some(());
        }
        if state < FIRST_BASE {
            let prefix = state as usize;
            if prefix > self.root.len[column] {
                return None;
            }
            let mask = self.prefix_mask[column][prefix];
            if *unplaced & mask != mask {
                return None;
            }
            *unplaced &= !mask;
            position.len[column] = prefix;
            return Some(());
        }
        let base = *NON_ACE_FACE.get((state - FIRST_BASE) as usize)?;
        let bit = 1_u64 << base;
        if *unplaced & bit == 0 {
            return None;
        }
        *unplaced &= !bit;
        position.len[column] = 0;
        position.push(column, base);
        Some(())
    }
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

#[inline]
fn take_cell(value: u64, unplaced: &mut u64) -> Option<Face> {
    if value == EMPTY_CELL {
        return Some(NONE);
    }
    if value > EMPTY_CELL {
        return None;
    }
    let bit = 1_u64 << value;
    if *unplaced & bit == 0 {
        return None;
    }
    *unplaced &= !bit;
    Some(value as Face)
}

impl<const ACTIVE_COLUMNS: usize, const ACTIVE_CELLS: usize, const PARENT_BITS: u32>
    StateCodec<Position> for Layout<ACTIVE_COLUMNS, ACTIVE_CELLS, PARENT_BITS>
{
    type Code = Code;

    #[inline]
    fn encode(&self, position: &Position) -> Option<Code> {
        Layout::encode(self, position)
    }

    #[inline]
    fn decode(&self, code: &Code) -> Option<Position> {
        Layout::decode(self, *code)
    }
}
