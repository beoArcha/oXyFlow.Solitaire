//! Exact 128-bit packed codec for Monte Carlo best-first search:
//! `[remaining, occupied | min_first | auto_close]` stored in `[u64; 2]` (24-byte arena nodes
//! relative to the root card order).

use super::grid::{GRID_SIZE, MAX_CARDS, MIN_FIRST_BITS, OCCUPIED_BITS, REMAINING_BITS};
use super::position::Position;
use crate::solver_models::search::StateCodec;
use crate::variant::MonteCarloRules;

const REMAINING_MASK: u64 = (1u64 << REMAINING_BITS) - 1;
const OCCUPIED_MASK: u64 = (1u64 << OCCUPIED_BITS) - 1;
const MIN_FIRST_MASK: u64 = (1u64 << MIN_FIRST_BITS) - 1;
const AUTO_CLOSE_SHIFT: u32 = OCCUPIED_BITS + MIN_FIRST_BITS;
const META_BITS: u32 = AUTO_CLOSE_SHIFT + 1;

pub(super) struct Layout {
    rules: MonteCarloRules,
    auto_close: bool,
    ranks: [u8; MAX_CARDS],
}

impl Layout {
    pub(super) fn of(root: &Position) -> Option<Self> {
        Some(Self {
            rules: root.rules,
            auto_close: root.auto_close,
            ranks: root.ranks,
        })
    }
}

impl StateCodec<Position> for Layout {
    type Code = [u64; 2];

    fn encode(&self, position: &Position) -> Option<[u64; 2]> {
        if position.auto_close != self.auto_close
            || position.remaining & !REMAINING_MASK != 0
            || u64::from(position.occupied) & !OCCUPIED_MASK != 0
            || usize::from(position.min_first) > GRID_SIZE
        {
            return None;
        }
        let meta = u64::from(position.occupied)
            | (u64::from(position.min_first) << OCCUPIED_BITS)
            | (u64::from(position.auto_close) << AUTO_CLOSE_SHIFT);
        Some([position.remaining, meta])
    }

    fn decode(&self, code: &[u64; 2]) -> Option<Position> {
        let [remaining, meta] = *code;
        if remaining & !REMAINING_MASK != 0 || meta >> META_BITS != 0 {
            return None;
        }
        let auto_close = ((meta >> AUTO_CLOSE_SHIFT) & 1) != 0;
        let occupied = (meta & OCCUPIED_MASK) as u32;
        let min_first = ((meta >> OCCUPIED_BITS) & MIN_FIRST_MASK) as u8;
        if auto_close != self.auto_close
            || usize::from(min_first) > GRID_SIZE
            || occupied.count_ones() > remaining.count_ones()
        {
            return None;
        }
        Some(Position {
            rules: self.rules,
            auto_close,
            ranks: self.ranks,
            remaining,
            occupied,
            min_first,
        })
    }
}
