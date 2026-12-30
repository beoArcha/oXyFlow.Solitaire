//! Sound adjacency-closure dead-position test for Monte Carlo Classic.
//!
//! # Soundness proof
//!
//! Let `R = [r_0, ..., r_{k-1}]` (`k = remaining.count_ones()`) be the compressed sequence of
//! remaining card ranks in deck order. Maintain a monotone bitmask `can_remove` over `0..k`
//! (initially `0`) and iterate to a fixed point over all same-rank pairs `i < j`:
//!
//! - **Initial adjacency (`now_adj || close_adj`):** before any card `< j` is removed
//!   (`removable_before == 0`), `(i, j)` can be removed only if:
//!   - no `Close` has moved `i` or `j` — either no `Close` occurred yet, or the grid was already
//!     packed, only cards `> j` were removed, and `Close` left `0..=j` unmoved — so `i` and `j`
//!     are already adjacent on the current grid (`now_adj`); or
//!   - `can_consolidate()` is true at the root and a `Close` packs `0..min(k, 25)` before any
//!     card `< j` is removed, placing `i` and `j` at adjacent slots `i, j < 25` (`close_adj`).
//! - **Grid entry (`removable_before > 0 && j - removable_before < 25`):** if at least one card
//!   `< j` is removed before the last `Close` preceding `(i, j)`, every card `< j` already removed
//!   belongs to `can_remove`, so at least `j - removable_before` cards precede `j`. Thus `j`
//!   cannot enter the 5x5 grid (slot `< 25`) until `j - removable_before < 25`.
//! - **Adjacency gap (`locked == 0 || (1 + locked <= 6 && j - i >= 4)`):** at the last `Close`
//!   before `(i, j)` is removed, the surviving cards strictly between `i` and `j` include all
//!   `locked` cards not in `can_remove` and at most `j - i - 1` cards in total, placing `i` and
//!   `j` at slot difference `d` in `[1 + locked, j - i]`. On a 5x5 grid two slots `u < v` are
//!   adjacent only when `v - u` is in `{1, 4, 5, 6}`, requiring `locked == 0` (to reach `1`) or
//!   `1 + locked <= 6 && j - i >= 4` (to overlap `[4, 6]`).
//!
//! By induction on the removal order of any winning move sequence from this position, every pair
//! `(a_t, b_t)` removed at step `t` satisfies either the initial-adjacency condition or both the
//! grid-entry and adjacency-gap conditions once steps `1..t-1` are in `can_remove`. Therefore
//! every card of a winnable position must be set in `can_remove` at the fixed point; if any card
//! is missing, no winning line exists.

use super::position::{COLS, GRID_SIZE, MAX_CARDS, Position, slots_adjacent};
use crate::solver_models::face::NONE;

/// Maximum index difference between two 8-directional adjacent cells on a 5x5 grid (`(r+1, c+1)`).
const MAX_ADJACENT_DELTA: usize = COLS + 1;
/// Minimum diagonal-down-left index difference between adjacent cells on a 5x5 grid (`(r+1, c-1)`).
const MIN_ROW_ADJACENT_DELTA: usize = COLS - 1;
const RANKS: usize = 13;
const MAX_PER_RANK: usize = 4;
/// Maximum same-rank pairs in a standard 52-card deck (`13 * C(4, 2)`).
const MAX_SAME_RANK_PAIRS: usize = RANKS * 6;

#[derive(Clone, Copy)]
struct SameRankPair {
    first: usize,
    second: usize,
    initially_adjacent: bool,
}

struct Compressed {
    count: usize,
    pairs: [SameRankPair; MAX_SAME_RANK_PAIRS],
    pair_len: usize,
}

struct RankBuckets {
    count: usize,
    by_rank: [[u8; MAX_PER_RANK]; RANKS],
    rank_len: [usize; RANKS],
    slot_of: [u8; MAX_CARDS],
}

fn group_by_rank(pos: &Position) -> Option<RankBuckets> {
    let mut buckets = RankBuckets {
        count: 0,
        by_rank: [[0; MAX_PER_RANK]; RANKS],
        rank_len: [0; RANKS],
        slot_of: [NONE; MAX_CARDS],
    };
    let mut occ = pos.occupied;
    let mut rem = pos.remaining;
    while rem != 0 {
        let card = rem.trailing_zeros() as usize;
        if occ != 0 {
            buckets.slot_of[buckets.count] = occ.trailing_zeros() as u8;
            occ &= occ - 1;
        }
        let rank = usize::from(pos.ranks[card]);
        let idx = *buckets.rank_len.get(rank)?;
        *buckets.by_rank[rank].get_mut(idx)? = buckets.count as u8;
        buckets.rank_len[rank] = idx + 1;
        buckets.count += 1;
        rem &= rem - 1;
    }
    Some(buckets)
}

fn is_initially_adjacent(
    slot_of: &[u8; MAX_CARDS],
    can_close: bool,
    first: usize,
    second: usize,
) -> bool {
    let now_adj = slot_of[first] != NONE
        && slot_of[second] != NONE
        && slots_adjacent(usize::from(slot_of[first]), usize::from(slot_of[second]));
    let close_adj = can_close && second < GRID_SIZE && slots_adjacent(first, second);
    now_adj || close_adj
}

fn compress_pairs(pos: &Position) -> Option<Compressed> {
    let buckets = group_by_rank(pos)?;
    let can_close = pos.can_consolidate();
    let empty = SameRankPair {
        first: 0,
        second: 0,
        initially_adjacent: false,
    };
    let mut pairs = [empty; MAX_SAME_RANK_PAIRS];
    let mut pair_len = 0usize;
    for (cards, &len) in buckets.by_rank.iter().zip(&buckets.rank_len) {
        let slice = &cards[..len];
        for (a, &first) in slice.iter().enumerate() {
            let first = usize::from(first);
            for &second in &slice[a + 1..] {
                let second = usize::from(second);
                pairs[pair_len] = SameRankPair {
                    first,
                    second,
                    initially_adjacent: is_initially_adjacent(
                        &buckets.slot_of,
                        can_close,
                        first,
                        second,
                    ),
                };
                pair_len += 1;
            }
        }
    }
    Some(Compressed {
        count: buckets.count,
        pairs,
        pair_len,
    })
}

fn can_pair_in_closure(pair: SameRankPair, can_remove: u64) -> bool {
    if pair.initially_adjacent {
        return true;
    }
    let before_second = (1u64 << pair.second) - 1;
    let removable_before = (before_second & can_remove).count_ones() as usize;
    let enters_grid = removable_before > 0 && pair.second - removable_before < GRID_SIZE;
    let between = before_second ^ ((1u64 << (pair.first + 1)) - 1);
    let locked = (between & !can_remove).count_ones() as usize;
    let close_enough = locked == 0
        || (locked < MAX_ADJACENT_DELTA && pair.second - pair.first >= MIN_ROW_ADJACENT_DELTA);
    enters_grid && close_enough
}

fn closure_step(pairs: &[SameRankPair], mut can_remove: u64) -> u64 {
    for &pair in pairs {
        let bits = (1u64 << pair.first) | (1u64 << pair.second);
        if can_remove & bits != bits && can_pair_in_closure(pair, can_remove) {
            can_remove |= bits;
        }
    }
    can_remove
}

/// Returns `true` when at least one remaining card can never reach an adjacent same-rank partner
/// in any legal continuation.
pub(super) fn is_dead(pos: &Position) -> bool {
    if pos.is_won() {
        return false;
    }
    let Some(data) = compress_pairs(pos) else {
        return false;
    };
    let all = (1u64 << data.count) - 1;
    let mut can_remove = 0u64;
    while can_remove != all {
        let next = closure_step(&data.pairs[..data.pair_len], can_remove);
        if next == can_remove {
            return true;
        }
        can_remove = next;
    }
    false
}
