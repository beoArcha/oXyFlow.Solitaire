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

mod decode;
mod encode;
mod parents;
mod tables;
#[cfg(test)]
mod tests;

use super::position::{DECK, MAX_COLUMNS, Position, SUITS};
use crate::rules::BuildRule;
#[cfg(test)]
use crate::solver_models::face::{NONE, RANKS};
use crate::solver_models::packed::Packed;
#[cfg(test)]
use crate::solver_models::packed::Writer;
use crate::solver_models::search::StateCodec;
use tables::{MAX_PREFIX, build_prefix_masks, col_head_u64};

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
        if !matches_shape::<ACTIVE_COLUMNS, ACTIVE_CELLS, PARENT_BITS>(root) {
            return None;
        }
        let root_head = std::array::from_fn(|column| col_head_u64(root.columns.raw(column)));
        let layout = Self {
            root: root.clone(),
            root_head,
            prefix_mask: build_prefix_masks(root)?,
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }
}

fn matches_shape<const COLUMNS: usize, const CELLS: usize, const PARENTS: u32>(
    root: &Position,
) -> bool {
    let rules_fit = if matches!(root.rules.build(), BuildRule::DownAlternating) {
        PARENTS == ALTERNATING_PARENT_BITS
    } else {
        PARENTS == SAME_SUIT_PARENT_BITS
    };
    rules_fit && root.column_count == COLUMNS && root.cell_count == CELLS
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
