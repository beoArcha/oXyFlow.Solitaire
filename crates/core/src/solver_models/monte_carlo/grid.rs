//! Fixed 5x5 grid geometry of Monte Carlo: 8-directional adjacency table and slot coordinates.

use crate::solver_models::face::NONE;

pub(super) const ROWS: usize = 5;
pub(super) const COLS: usize = 5;
pub(super) const GRID_SIZE: usize = ROWS * COLS;
pub(super) const MAX_CARDS: usize = 52;
pub(super) const REMAINING_BITS: u32 = 52;
pub(super) const OCCUPIED_BITS: u32 = 25;
pub(super) const OPTION_BIT: u32 = REMAINING_BITS + OCCUPIED_BITS;
pub(super) const MIN_FIRST_BITS: u32 = 5;
/// Number of unordered 8-directional adjacent slot pairs on a 5x5 grid.
pub(super) const ADJACENT_PAIR_COUNT: usize = 72;
/// Sum of 0-based rank indices for two cards whose values (`rank + 1`) add up to 13.
pub(super) const THIRTEEN_RANK_SUM: u8 = 11;

const _: () = {
    assert!(GRID_SIZE == 25);
    assert!(MAX_CARDS == 52);
    assert!(GRID_SIZE < (1 << MIN_FIRST_BITS));
    assert!(OPTION_BIT + 1 + MIN_FIRST_BITS <= 128);
};

/// Whether two reading-order slots on the 5x5 grid touch horizontally, vertically or diagonally.
#[inline]
pub(super) const fn slots_adjacent(first: usize, second: usize) -> bool {
    let r1 = first / COLS;
    let c1 = first % COLS;
    let r2 = second / COLS;
    let c2 = second % COLS;
    first != second && r1.abs_diff(r2) <= 1 && c1.abs_diff(c2) <= 1
}

const fn build_adjacent_pairs() -> [(u8, u8); ADJACENT_PAIR_COUNT] {
    let mut pairs = [(0u8, 0u8); ADJACENT_PAIR_COUNT];
    let mut len = 0;
    let mut first = 0usize;
    while first < GRID_SIZE {
        let mut second = first + 1;
        while second < GRID_SIZE {
            if slots_adjacent(first, second) {
                pairs[len] = (first as u8, second as u8);
                len += 1;
            }
            second += 1;
        }
        first += 1;
    }
    assert!(len == ADJACENT_PAIR_COUNT);
    pairs
}

/// Every 8-directional adjacent pair `(first, second)` with `first < second`, in reading order.
pub(super) const ADJACENT_PAIRS: [(u8, u8); ADJACENT_PAIR_COUNT] = build_adjacent_pairs();

const fn build_pair_codes() -> [[u8; GRID_SIZE]; GRID_SIZE] {
    let mut table = [[NONE; GRID_SIZE]; GRID_SIZE];
    let mut index = 0;
    while index < ADJACENT_PAIR_COUNT {
        let (first, second) = ADJACENT_PAIRS[index];
        table[first as usize][second as usize] = index as u8;
        index += 1;
    }
    table
}

/// Maps `(first, second)` to its index in [`ADJACENT_PAIRS`], or `NONE` when not an ordered
/// adjacent pair.
pub(super) const PAIR_INDEX: [[u8; GRID_SIZE]; GRID_SIZE] = build_pair_codes();

#[inline]
pub(super) fn nth_set_bit(mut mask: u64, nth: u32) -> Option<u8> {
    for _ in 0..nth {
        if mask == 0 {
            return None;
        }
        mask &= mask - 1;
    }
    (mask != 0).then(|| mask.trailing_zeros() as u8)
}

/// The earliest cards of the root with the ranks of the remaining ones, in the same order.
#[inline]
pub(super) fn earliest_equal(ranks: &[u8; MAX_CARDS], mut remaining: u64) -> u64 {
    let mut earliest = 0u64;
    let mut next = 0usize;
    while remaining != 0 {
        let rank = ranks[remaining.trailing_zeros() as usize];
        while ranks[next] != rank {
            next += 1;
        }
        earliest |= 1u64 << next;
        next += 1;
        remaining &= remaining - 1;
    }
    earliest
}
