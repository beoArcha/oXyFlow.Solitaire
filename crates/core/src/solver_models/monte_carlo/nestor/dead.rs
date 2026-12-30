//! Sound buried-card reachability closure dead test for Nestor.
//!
//! # Soundness proof
//!
//! Relax the rules: a card whose rank `r` has at least two cards that have been reachable so far
//! (`exposed[r] >= 2`) may leave alone, and it still counts afterwards. Starting from the cards
//! that are open now, the closure takes away every such card and adds the cards this opens: the one
//! beneath a column top, and in a reserve row the one before the open card.
//!
//! By induction on the removal order of any winning move sequence `m_1, ..., m_L`, when pair
//! `(a_t, b_t)` of rank `r` is removed at step `t`, every card that covered `a_t` or `b_t` left in
//! steps `1..t-1` and so also leaves in the closure. Hence both distinct cards are counted in
//! `exposed[r]` (`>= 2`), which never decreases, and the closure takes them away too. A winnable
//! position is therefore always emptied, and one that is not emptied has no winning line. The
//! argument needs only that a removal never covers a card, which holds with all four reserve cards
//! open and in a reserve row alike.

use super::position::{COLUMNS, FREE_CARDS, Position, RANKS};

/// What the closure has not taken away yet, and how many cards of each rank it has reached.
struct Closure<'a> {
    pos: &'a Position,
    heights: [u8; COLUMNS],
    reserve: u8,
    exposed: [u8; RANKS],
}

impl<'a> Closure<'a> {
    fn of(pos: &'a Position) -> Self {
        let mut closure = Self {
            pos,
            heights: pos.heights,
            reserve: pos.free_mask,
            exposed: [0; RANKS],
        };
        for col in 0..COLUMNS {
            closure.expose_top(col);
        }
        closure.expose_reserve(pos.open_reserve(pos.free_mask));
        closure
    }

    fn top(&self, col: usize) -> Option<usize> {
        let below_top = usize::from(self.heights[col]).checked_sub(1)?;
        Some(usize::from(self.pos.columns[col][below_top]))
    }

    fn expose_top(&mut self, col: usize) {
        if let Some(rank) = self.top(col) {
            self.exposed[rank] += 1;
        }
    }

    fn expose_reserve(&mut self, slots: u8) {
        for slot in (0..FREE_CARDS).filter(|&slot| slots & (1u8 << slot) != 0) {
            self.exposed[usize::from(self.pos.free[slot])] += 1;
        }
    }

    fn take_tops(&mut self) -> bool {
        let mut taken = false;
        for col in 0..COLUMNS {
            if self.top(col).is_some_and(|rank| self.exposed[rank] >= 2) {
                self.heights[col] -= 1;
                self.expose_top(col);
                taken = true;
            }
        }
        taken
    }

    fn take_reserve(&mut self) -> bool {
        let open = self.pos.open_reserve(self.reserve);
        let taken = (0..FREE_CARDS)
            .filter(|&slot| open & (1u8 << slot) != 0)
            .filter(|&slot| self.exposed[usize::from(self.pos.free[slot])] >= 2)
            .fold(0, |slots, slot| slots | (1u8 << slot));
        self.reserve &= !taken;
        self.expose_reserve(self.pos.open_reserve(self.reserve) & !open);
        taken != 0
    }
}

/// Returns `true` when at least one remaining card can never reach a matching partner in any legal
/// continuation.
pub(super) fn is_dead(pos: &Position) -> bool {
    let mut closure = Closure::of(pos);
    while closure.take_tops() | closure.take_reserve() {}
    closure.reserve != 0 || closure.heights != [0; COLUMNS]
}
