//! Compact position of Monte Carlo (Classic and Thirteens).
//!
//! # Card-order invariance
//!
//! Let `S[0..N]` (`N <= 52`) be the root's occupied grid cards in reading order followed by its
//! stock cards in draw order (`stock.iter().rev()`). Removing a pair or a lone King only clears
//! grid slots without moving cards or touching the stock, and closing gaps compacts surviving grid
//! cards in reading order and appends popped stock cards into slots `0..min(25, |remaining|)`. By
//! induction, at every reachable position (including mid-game roots with gaps), the
//! `m = occupied.count_ones()` cards on the grid are always the first `m` set bits of `remaining`
//! placed into the `m` set bits of `occupied`, and the stock holds the rest of `remaining` in
//! order. Closing gaps changes the grid iff `occupied != (1 << min(|remaining|, 25)) - 1`.
//!
//! # Equal tables have one key
//!
//! What can still happen depends only on `occupied`, on the ranks of the remaining cards in order
//! and on the rules, never on which of several equal ranks is left. Two masks with the same ranks
//! in the same order are therefore one table, and the key holds the same mask for both: the
//! earliest cards of the root that spell this row of ranks, chosen greedily from the front
//! (`earliest_equal`). The choice depends only on the ranks and spells them exactly, so two keys
//! are equal if and only if the tables are. A state in the proof below means such a table: the
//! proof speaks of slots, occupancy and the order of removals only, and a removal set read as slots
//! leads from equal tables to equal tables.
//!
//! # Canonical removal order and soundness of the 77-bit visited key
//!
//! Between two gap closings, every removal (`Remove { first, second }` with `first < second`, or
//! `RemoveLone { slot }` in Thirteens with `first = slot`) only empties its grid slot(s) without
//! enabling any new move. Overlapping pairs share a slot and are mutually exclusive (both branches
//! are explored starting from `min_first = 0`), while disjoint removals (including lone Kings,
//! which never pair with another card) commute to the exact same state. Enforcing
//! `first >= min_first` (setting `min_first = first + 1` after any removal and resetting to `0` on
//! `Close`) visits each independent set of removals in its unique ascending-`first` order.
//!
//! Omitting `min_first` from the visited key `(occupied << 52) | cards` (77 bits) preserves
//! reachability of every **winnable** state for any complete search order (DFS, BFS or best-first)
//! and any root, even when a sound dead test drops dead states before insertion:
//!
//! 1. Every state on a path to a winnable state is itself winnable, so a sound dead test never
//!    drops it; dead states may be skipped without affecting the argument below.
//! 2. Suppose an epoch starts at a packed winnable state `B` that was first inserted into `seen`
//!    via trailing removals `T` (possible only with an empty stock, where every slot of `T` is
//!    `>= m = B.occupied.count_ones()`). Tracing back to `B`'s `min_first = 0` ancestor `Q` merges
//!    `T` with any removals taken in `B` (all in slots `< m`) into one epoch starting at `Q` with
//!    `min_first = 0`.
//! 3. Suppose a reachable winnable state `C = (R, O)` were never inserted into `seen`. Among all
//!    pairs `(S*, M*)` where `S*` was expanded with `min_first = 0` and applying the disjoint
//!    removal set `M*` from `S*` reaches `C`, choose one that maximizes `(e_k.first, ..., e_1.first)`
//!    lexicographically (with `M* = {e_1, ..., e_k}` sorted by ascending `first`). Because every
//!    prefix `X_0, ..., X_k = C` of `e_1, ..., e_k` can reach the winnable state `C`, every `X_i`
//!    is winnable and never rejected by `is_dead`. Let `X_i` be the last prefix inserted into
//!    `seen`, via some expanded node `Y` (also winnable, so never dropped). Because `X_{i+1}` was
//!    not inserted, `Y` blocked `e_{i+1}`, so `Y.min_first > e_{i+1}.first`. Tracing `Y` back to
//!    its `min_first = 0` epoch root `S'` gives a removal set `M'` disjoint from
//!    `{e_{i+1}, ..., e_k}`, whose cards still sit at identical slots in `S'`. Hence
//!    `M' ∪ {e_{i+1}, ..., e_k}` is a valid removal set from `S'` reaching `C` containing
//!    `f.first = Y.min_first - 1 > e_{i+1}.first` (strict because `f.first` is empty in `Y` while
//!    `e_{i+1}.first` is occupied), making its reverse-sorted `first` tuple strictly larger than
//!    `M*`'s — contradicting the choice of `(S*, M*)`.
//!
//! # Why free Kings are not removed automatically in Thirteens
//!
//! Removing a King before a `Close` shifts every later card one slot earlier on the next `Close`.
//! Keeping a King on the grid as a spacer across a `Close` can align a later pair onto adjacent
//! slots that would otherwise become non-adjacent (verified by an explicit 12-card counterexample
//! in the tests). Lone Kings are therefore searched as ordinary steps rather than settled.
//!
//! # Automatic gap closing (`monte_carlo_auto_close`)
//!
//! When `auto_close` is enabled, `Move::Stock` (`Step::Close`) is never legal and every removal
//! immediately packs the surviving grid cards and refills from the stock, resetting `min_first`
//! to `0`. Enforcing `first >= min_first` across auto-close moves is unsound because packing after
//! removing a later pair shifts cards leftward and can create a new adjacent pair with a smaller
//! `first` slot (verified by an explicit counterexample in `options_tests.rs`). The visited key
//! places `auto_close` in bit 77 (`0` for default rules, leaving default keys unchanged) so keys
//! from different option values never collide in a shared table.

use super::grid::{
    GRID_SIZE, MAX_CARDS, OPTION_BIT, REMAINING_BITS, THIRTEEN_RANK_SUM, earliest_equal,
    nth_set_bit,
};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::face::{KING, NONE, cards_of};
use crate::variant::MonteCarloRules;

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    pub(super) rules: MonteCarloRules,
    pub(super) auto_close: bool,
    pub(super) ranks: [u8; MAX_CARDS],
    pub(super) remaining: u64,
    pub(super) occupied: u32,
    pub(super) min_first: u8,
}

impl Position {
    /// Reads a Monte Carlo snapshot under `rules` with default options (`auto_close = false`).
    #[cfg(test)]
    pub(in crate::solver_models) fn from_piles(
        rules: MonteCarloRules,
        piles: &[PileSnapshot],
    ) -> Option<Self> {
        Self::from_piles_with(rules, false, piles)
    }

    /// Reads a Monte Carlo snapshot under `rules` and `auto_close`. Returns `None` if any grid
    /// slot holds more than one card or the total cards across grid and stock exceed a standard
    /// deck.
    pub(in crate::solver_models) fn from_piles_with(
        rules: MonteCarloRules,
        auto_close: bool,
        piles: &[PileSnapshot],
    ) -> Option<Self> {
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
            *ranks.get_mut(len)? = tc.card.rank.index();
            len += 1;
        }
        let remaining = if len == 0 { 0 } else { (1u64 << len) - 1 };
        Some(Self {
            rules,
            auto_close,
            ranks,
            remaining,
            occupied,
            min_first: 0,
        })
    }

    #[inline]
    pub(super) fn pairs_match(&self, rank_a: u8, rank_b: u8) -> bool {
        match self.rules {
            MonteCarloRules::Classic => rank_a == rank_b,
            MonteCarloRules::Thirteens => rank_a + rank_b == THIRTEEN_RANK_SUM,
        }
    }

    #[inline]
    pub(super) fn removes_alone(&self, rank: u8) -> bool {
        self.rules == MonteCarloRules::Thirteens && rank == KING
    }

    #[inline]
    pub(super) fn is_won(&self) -> bool {
        self.remaining == 0
    }

    #[inline]
    fn packed_occupied(&self) -> u32 {
        let count = self.remaining.count_ones().min(GRID_SIZE as u32);
        (1u32 << count) - 1
    }

    #[inline]
    pub(super) fn has_unpacked_grid(&self) -> bool {
        self.occupied != self.packed_occupied()
    }

    #[inline]
    pub(super) fn can_consolidate(&self) -> bool {
        !self.auto_close && self.has_unpacked_grid()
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
    fn finish_removal(&mut self, first: u8) {
        if self.auto_close {
            self.consolidate();
        } else {
            self.min_first = first + 1;
        }
    }

    #[inline]
    pub(super) fn remove_pair(&mut self, first: u8, second: u8) {
        let (Some(card_a), Some(card_b)) = (self.card_at_slot(first), self.card_at_slot(second))
        else {
            return;
        };
        self.occupied &= !((1u32 << first) | (1u32 << second));
        self.remaining &= !((1u64 << card_a) | (1u64 << card_b));
        self.finish_removal(first);
    }

    #[inline]
    pub(super) fn remove_lone(&mut self, slot: u8) {
        let Some(card) = self.card_at_slot(slot) else {
            return;
        };
        self.occupied &= !(1u32 << slot);
        self.remaining &= !(1u64 << card);
        self.finish_removal(slot);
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

    /// Exact 78-bit key relative to the root card sequence, one for all equal tables: the ranks
    /// that are left as the earliest cards that spell them (52 bits), occupied
    /// grid slots (25 bits), and `auto_close` (1 bit at bit 77, zero for default rules).
    /// `min_first` is intentionally excluded; see the proof in the module docs.
    #[inline]
    pub(super) fn key(&self) -> u128 {
        (u128::from(self.auto_close) << OPTION_BIT)
            | (u128::from(self.occupied) << REMAINING_BITS)
            | u128::from(earliest_equal(&self.ranks, self.remaining))
    }

    #[cfg(test)]
    pub(super) fn same_exact(&self, other: &Self) -> bool {
        self.rules == other.rules
            && self.auto_close == other.auto_close
            && self.ranks == other.ranks
            && self.remaining == other.remaining
            && self.occupied == other.occupied
            && self.min_first == other.min_first
    }

    #[cfg(test)]
    pub(super) fn same_state(&self, other: &Self) -> bool {
        if self.rules != other.rules
            || self.auto_close != other.auto_close
            || self.occupied != other.occupied
            || self.cards_left() != other.cards_left()
        {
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
