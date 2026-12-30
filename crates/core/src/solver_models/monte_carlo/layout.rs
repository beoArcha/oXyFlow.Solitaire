//! Exact 128-bit packed codec for Monte Carlo best-first search: `[remaining, occupied | min_first]`
//! stored in `[u64; 2]` (24-byte arena nodes relative to the root card order).

use super::position::{
    GRID_SIZE, MAX_CARDS, MIN_FIRST_BITS, OCCUPIED_BITS, Position, REMAINING_BITS,
};
use crate::solver_models::search::StateCodec;

const REMAINING_MASK: u64 = (1u64 << REMAINING_BITS) - 1;
const OCCUPIED_MASK: u64 = (1u64 << OCCUPIED_BITS) - 1;
const META_BITS: u32 = OCCUPIED_BITS + MIN_FIRST_BITS;

pub(super) struct Layout {
    ranks: [u8; MAX_CARDS],
}

impl Layout {
    pub(super) fn of(root: &Position) -> Option<Self> {
        Some(Self { ranks: root.ranks })
    }
}

impl StateCodec<Position> for Layout {
    type Code = [u64; 2];

    fn encode(&self, position: &Position) -> Option<[u64; 2]> {
        if position.remaining & !REMAINING_MASK != 0
            || u64::from(position.occupied) & !OCCUPIED_MASK != 0
            || usize::from(position.min_first) > GRID_SIZE
        {
            return None;
        }
        let meta = u64::from(position.occupied) | (u64::from(position.min_first) << OCCUPIED_BITS);
        Some([position.remaining, meta])
    }

    fn decode(&self, code: &[u64; 2]) -> Option<Position> {
        let [remaining, meta] = *code;
        if remaining & !REMAINING_MASK != 0 || meta >> META_BITS != 0 {
            return None;
        }
        let occupied = (meta & OCCUPIED_MASK) as u32;
        let min_first = (meta >> OCCUPIED_BITS) as u8;
        if usize::from(min_first) > GRID_SIZE || occupied.count_ones() > remaining.count_ones() {
            return None;
        }
        Some(Position {
            ranks: self.ranks,
            remaining,
            occupied,
            min_first,
        })
    }
}
