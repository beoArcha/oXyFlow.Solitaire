//! Sound adjacency-closure dead-position test for Monte Carlo (Classic and Thirteens).
//!
//! # Soundness proof
//!
//! Let `R = [r_0, ..., r_{k-1}]` (`k = remaining.count_ones()`) be the compressed sequence of
//! remaining card ranks in deck order. Maintain a monotone bitmask `can_remove` over `0..k`
//! (initially `0`) and iterate to a fixed point over every legal pair rule match `i < j` (same
//! rank in Classic, rank sum 13 in Thirteens) and every lone King `i` (in Thirteens):
//!
//! - **Lone King (`Thirteens`, `i - removable_before < 25`):** card `i` can leave alone once it
//!   sits on the 5x5 grid. When `i < 25`, card `i` is already on the grid or enters on an
//!   immediate `Close` (`i - 0 < 25` holds immediately). When `i >= 25`, every card `< i` removed
//!   before the `Close` that brings `i` onto the grid belongs to `can_remove`, leaving at least
//!   `i - removable_before` cards before `i`, so `i` cannot reach a slot `< 25` until
//!   `i - removable_before < 25` (which automatically forces `removable_before >= 1`).
//! - **Initial pair adjacency (`now_adj || close_adj`):** before any card `< j` is removed
//!   (`removable_before == 0`), `(i, j)` can pair only if:
//!   - no `Close` (manual or automatic) has moved `i` or `j` — either no `Close` occurred yet, or
//!     the grid was already packed, only cards `> j` were removed, and `Close` left `0..=j`
//!     unmoved — so `i` and `j` are already adjacent on the current grid (`now_adj`); or
//!   - `has_unpacked_grid()` is true at the root and a `Close` (either a manual `Move::Stock`, or
//!     an automatic close triggered by removing a card `> j` under `auto_close`) packs
//!     `0..min(k, 25)` before any card `< j` is removed, placing `i` and `j` at adjacent slots
//!     `i, j < 25` (`close_adj`).
//! - **Grid entry (`removable_before > 0 && j - removable_before < 25`):** if at least one card
//!   `< j` is removed before the last `Close` preceding `(i, j)`, every card `< j` already removed
//!   belongs to `can_remove`, so at least `j - removable_before` cards precede `j`. Thus `j`
//!   cannot enter the 5x5 grid (slot `< 25`) until `j - removable_before < 25`.
//! - **Adjacency gap (`locked == 0 || (locked < 6 && j - i >= 4)`):** at the last `Close` before
//!   `(i, j)` is removed, the surviving cards strictly between `i` and `j` include all `locked`
//!   cards not in `can_remove` and at most `j - i - 1` cards in total, placing `i` and `j` at slot
//!   difference `d` in `[1 + locked, j - i]`. On a 5x5 grid two slots `u < v` are adjacent only
//!   when `v - u` is in `{1, 4, 5, 6}`, requiring `locked == 0` or `locked < 6 && j - i >= 4`.
//!
//! Because every legal winning line under `auto_close` corresponds to a valid winning line that
//! closes gaps immediately after every removal, the same induction proves soundness for both
//! `auto_close = false` and `auto_close = true` (including synthetic gapped roots).
//!
//! By induction on the removal order of any winning move sequence from this position, every lone
//! King satisfies `i - removable_before < 25` and every pair `(a_t, b_t)` satisfies either the
//! initial-adjacency condition or both the grid-entry and adjacency-gap conditions once steps
//! `1..t-1` are in `can_remove`. Therefore every card of a winnable position must be set in
//! `can_remove` at the fixed point; if any card is missing, no winning line exists.

mod compress;

use super::grid::{COLS, GRID_SIZE};
use super::position::Position;
use compress::{Compressed, MatchPair, compress};

/// Maximum index difference between two 8-directional adjacent cells on a 5x5 grid (`(r+1, c+1)`).
const MAX_ADJACENT_DELTA: usize = COLS + 1;
/// Minimum diagonal-down-left index difference between adjacent cells on a 5x5 grid (`(r+1, c-1)`).
const MIN_ROW_ADJACENT_DELTA: usize = COLS - 1;

fn can_pair_in_closure(pair: MatchPair, can_remove: u64) -> bool {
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

fn can_king_in_closure(index: usize, can_remove: u64) -> bool {
    let removable_before = (((1u64 << index) - 1) & can_remove).count_ones() as usize;
    index - removable_before < GRID_SIZE
}

fn closure_step(data: &Compressed, mut can_remove: u64) -> u64 {
    for &king in &data.kings[..data.king_len] {
        let index = usize::from(king);
        let bit = 1u64 << index;
        if can_remove & bit == 0 && can_king_in_closure(index, can_remove) {
            can_remove |= bit;
        }
    }
    for &pair in &data.pairs[..data.pair_len] {
        let bits = (1u64 << pair.first) | (1u64 << pair.second);
        if can_remove & bits != bits && can_pair_in_closure(pair, can_remove) {
            can_remove |= bits;
        }
    }
    can_remove
}

/// Returns `true` when at least one remaining card can never be removed in any legal continuation.
pub(super) fn is_dead(pos: &Position) -> bool {
    if pos.is_won() {
        return false;
    }
    let Some(data) = compress(pos) else {
        return false;
    };
    let all = (1u64 << data.count) - 1;
    let mut can_remove = 0u64;
    while can_remove != all {
        let next = closure_step(&data, can_remove);
        if next == can_remove {
            return true;
        }
        can_remove = next;
    }
    false
}
