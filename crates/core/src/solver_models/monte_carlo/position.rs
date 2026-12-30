//! Compact position of Monte Carlo Classic.
//!
//! # Card-order invariance
//!
//! Let `S[0..N]` (`N <= 52`) be the root's occupied grid cards in reading order followed by its
//! stock cards in draw order (`stock.iter().rev()`). Removing a pair only clears two grid slots
//! without moving cards or touching the stock, and closing gaps compacts surviving grid cards in
//! reading order and appends popped stock cards into slots `0..min(25, |remaining|)`. By
//! induction, at every reachable position (including mid-game roots with gaps), the
//! `m = occupied.count_ones()` cards on the grid are always the first `m` set bits of `remaining`
//! placed into the `m` set bits of `occupied`, and the stock holds the rest of `remaining` in
//! order. Closing gaps changes the grid iff `occupied != (1 << min(|remaining|, 25)) - 1`.
//!
//! # Canonical pair order and soundness of the 77-bit visited key
//!
//! Between two gap closings, removing a pair `(a, b)` only empties slots `a` and `b` without
//! enabling any new pair. Pairs that share a slot are mutually exclusive (both branches are
//! explored starting from `min_first = 0`), while disjoint pairs commute to the exact same state.
//! Enforcing `first >= min_first` (setting `min_first = first + 1` after a pair and resetting to
//! `0` on `Close`) visits each independent set of pairs in its unique ascending-`first` order.
//!
//! Omitting `min_first` from the visited key `(occupied << 52) | remaining` (77 bits) preserves
//! reachability of every **winnable** state for any complete search order (DFS, BFS or best-first)
//! and any root, even when a sound dead test drops dead states before insertion:
//!
//! 1. Every state on a path to a winnable state is itself winnable, so a sound dead test never
//!    drops it; dead states may be skipped without affecting the argument below.
//! 2. Suppose an epoch starts at a packed winnable state `B` that was first inserted into `seen`
//!    via trailing pair removals `T` (possible only with an empty stock, where every slot of `T`
//!    is `>= m = B.occupied.count_ones()`). Tracing back to `B`'s `min_first = 0` ancestor `Q`
//!    merges `T` with any pairs taken in `B` (all in slots `< m`) into one epoch starting at `Q`
//!    with `min_first = 0`.
//! 3. Suppose a reachable winnable state `C = (R, O)` were never inserted into `seen`. Among all
//!    pairs `(S*, M*)` where `S*` was expanded with `min_first = 0` and removing the matching
//!    `M*` from `S*` reaches `C`, choose one that maximizes `(e_k.first, ..., e_1.first)`
//!    lexicographically (with `M* = {e_1, ..., e_k}` sorted by ascending `first`). Because every
//!    prefix `X_0, ..., X_k = C` of `e_1, ..., e_k` can reach the winnable state `C`, every `X_i`
//!    is winnable and never rejected by `is_dead`. Let `X_i` be the last prefix inserted into
//!    `seen`, via some expanded node `Y` (also winnable, so never dropped). Because `X_{i+1}` was
//!    not inserted, `Y` blocked `e_{i+1}`, so `Y.min_first > e_{i+1}.first`. Tracing `Y` back to
//!    its `min_first = 0` epoch root `S'` gives a matching `M'` disjoint from
//!    `{e_{i+1}, ..., e_k}`, whose cards still sit at identical slots in `S'`. Hence
//!    `M' ∪ {e_{i+1}, ..., e_k}` is a valid matching from `S'` reaching `C` containing
//!    `f.first = Y.min_first - 1 > e_{i+1}.first` (strict because `f.first` is empty in `Y` while
//!    `e_{i+1}.first` is occupied), making its reverse-sorted `first` tuple strictly larger than
//!    `M*`'s — contradicting the choice of `(S*, M*)`.

use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::face::{NONE, cards_of};

pub(super) const ROWS: usize = 5;
pub(super) const COLS: usize = 5;
pub(super) const GRID_SIZE: usize = ROWS * COLS;
pub(super) const MAX_CARDS: usize = 52;
pub(super) const REMAINING_BITS: u32 = 52;
pub(super) const OCCUPIED_BITS: u32 = 25;
pub(super) const MIN_FIRST_BITS: u32 = 5;
/// Number of unordered 8-directional adjacent slot pairs on a 5x5 grid.
pub(super) const ADJACENT_PAIR_COUNT: usize = 72;

const _: () = {
    assert!(GRID_SIZE == 25);
    assert!(MAX_CARDS == 52);
    assert!(GRID_SIZE < (1 << MIN_FIRST_BITS));
    assert!(REMAINING_BITS + OCCUPIED_BITS + MIN_FIRST_BITS <= 128);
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

/// Returns the `nth` set bit index (0-based) of `mask`, or `None` if fewer than `nth + 1` bits
/// are set.
#[inline]
fn nth_set_bit(mut mask: u64, nth: u32) -> Option<u8> {
    for _ in 0..nth {
        if mask == 0 {
            return None;
        }
        mask &= mask - 1;
    }
    (mask != 0).then(|| mask.trailing_zeros() as u8)
}

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    pub(super) ranks: [u8; MAX_CARDS],
    pub(super) remaining: u64,
    pub(super) occupied: u32,
    pub(super) min_first: u8,
}

impl Position {
    /// Reads a Monte Carlo Classic snapshot. Returns `None` if any grid slot holds more than one
    /// card or the total cards across grid and stock exceed a standard deck.
    pub(in crate::solver_models) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        let mut ranks = [NONE; MAX_CARDS];
        let mut occupied = 0u32;
        let mut len = 0usize;
        for slot in 0..GRID_SIZE {
            let cards = cards_of(piles, PileRef::Tableau(u8::try_from(slot).ok()?));
            if cards.len() > 1 {
                return None;
            }
            if let Some(tc) = cards.first() {
                ranks[len] = tc.card.rank.index();
                occupied |= 1u32 << slot;
                len += 1;
            }
        }
        for tc in cards_of(piles, PileRef::Stock).iter().rev() {
            if len >= MAX_CARDS {
                return None;
            }
            ranks[len] = tc.card.rank.index();
            len += 1;
        }
        let remaining = if len == 0 { 0 } else { (1u64 << len) - 1 };
        Some(Self {
            ranks,
            remaining,
            occupied,
            min_first: 0,
        })
    }

    #[inline]
    pub(super) fn is_won(&self) -> bool {
        self.remaining == 0
    }

    /// Packed mask for the grid after closing gaps and refilling from the stock.
    #[inline]
    fn packed_occupied(&self) -> u32 {
        let count = self.remaining.count_ones().min(GRID_SIZE as u32);
        (1u32 << count) - 1
    }

    #[inline]
    pub(super) fn can_consolidate(&self) -> bool {
        self.occupied != self.packed_occupied()
    }

    /// Maps each occupied grid slot to its index in `self.ranks`, and empty slots to `NONE`.
    #[inline]
    pub(super) fn slot_cards(&self) -> [u8; GRID_SIZE] {
        let mut cards = [NONE; GRID_SIZE];
        let mut occ = self.occupied;
        let mut rem = self.remaining;
        while occ != 0 {
            let slot = occ.trailing_zeros() as usize;
            let card = rem.trailing_zeros() as u8;
            cards[slot] = card;
            occ &= occ - 1;
            rem &= rem - 1;
        }
        cards
    }

    #[inline]
    fn card_at_slot(&self, slot: u8) -> Option<u8> {
        let bit = 1u32 << slot;
        if self.occupied & bit == 0 {
            return None;
        }
        let before = (self.occupied & (bit - 1)).count_ones();
        nth_set_bit(self.remaining, before)
    }

    #[inline]
    pub(super) fn remove_pair(&mut self, first: u8, second: u8) {
        let (Some(card_a), Some(card_b)) = (self.card_at_slot(first), self.card_at_slot(second))
        else {
            return;
        };
        self.occupied &= !((1u32 << first) | (1u32 << second));
        self.remaining &= !((1u64 << card_a) | (1u64 << card_b));
        self.min_first = first + 1;
    }

    #[inline]
    pub(super) fn consolidate(&mut self) {
        self.occupied = self.packed_occupied();
        self.min_first = 0;
    }

    #[inline]
    pub(super) fn cards_left(&self) -> u32 {
        self.remaining.count_ones()
    }

    /// Exact 77-bit key relative to the root card sequence: remaining cards (52 bits) and
    /// occupied grid slots (25 bits). `min_first` is intentionally excluded; see the proof in the
    /// module docs.
    #[inline]
    pub(super) fn key(&self) -> u128 {
        (u128::from(self.occupied) << REMAINING_BITS) | u128::from(self.remaining)
    }

    #[cfg(test)]
    pub(super) fn same_exact(&self, other: &Self) -> bool {
        self.ranks == other.ranks
            && self.remaining == other.remaining
            && self.occupied == other.occupied
            && self.min_first == other.min_first
    }

    #[cfg(test)]
    pub(super) fn same_state(&self, other: &Self) -> bool {
        if self.occupied != other.occupied || self.cards_left() != other.cards_left() {
            return false;
        }
        let mut rem_a = self.remaining;
        let mut rem_b = other.remaining;
        while rem_a != 0 {
            let idx_a = rem_a.trailing_zeros() as usize;
            let idx_b = rem_b.trailing_zeros() as usize;
            if self.ranks[idx_a] != other.ranks[idx_b] {
                return false;
            }
            rem_a &= rem_a - 1;
            rem_b &= rem_b - 1;
        }
        true
    }
}
