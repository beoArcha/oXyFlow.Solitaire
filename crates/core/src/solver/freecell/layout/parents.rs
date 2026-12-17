//! Parent-bit encoding and tail reconstruction for the FreeCell packed layout.

use super::super::position::{COLUMN_CAPACITY, Position};
use super::tables::{CHILDREN, FIRST_OF_SECOND_PAIR, child_of, child_of_same_suit, fits_tail_for};
use super::{Layout, SAME_SUIT_PARENT_BITS};
use crate::solver::board::Unplaced;
use crate::solver::face::{Face, NONE};

impl<const ACTIVE_COLUMNS: usize, const ACTIVE_CELLS: usize, const PARENT_BITS: u32>
    Layout<ACTIVE_COLUMNS, ACTIVE_CELLS, PARENT_BITS>
{
    #[inline]
    pub(super) fn tail_parents(&self, tail: &[Face]) -> Option<u64> {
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
}

pub(super) fn decode_tails<const ACTIVE_COLUMNS: usize>(
    position: &mut Position,
    unplaced: &mut Unplaced,
    parents: u64,
    same_suit: bool,
) -> Option<()> {
    for column in 0..ACTIVE_COLUMNS {
        if unplaced.0 == 0 {
            break;
        }
        let Some(mut top) = position.columns.top(column) else {
            continue;
        };
        while let Some(card) = next_child(top, parents, unplaced.0, same_suit) {
            if position.columns.len(column) >= COLUMN_CAPACITY {
                return None;
            }
            unplaced.take(card)?;
            position.columns.push(column, card);
            top = card;
        }
    }
    Some(())
}

#[inline]
fn next_child(top: Face, parents: u64, unplaced: u64, same_suit: bool) -> Option<Face> {
    if same_suit {
        child_of_same_suit(top, unplaced)
    } else {
        child_of(top, parents, unplaced)
    }
}
