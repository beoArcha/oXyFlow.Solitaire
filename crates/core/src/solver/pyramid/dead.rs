//! Sound dead-position checks for Pyramid (Relaxed and Classic).
//!
//! A position is dead when no legal sequence of removals can clear the required cards:
//! - some non-king value has more cards on the pyramid than partners (`13 - v`) left on the table;
//! - in Classic (where every card must leave), some value and its partner differ in total count;
//! - some non-king pyramid card has no partner in the talon and every remaining pyramid partner
//!   either covers it or is covered by it (directly or transitively), so neither can ever be
//!   available at the same time.

use super::position::{COVERS, PLACES, POSITIONS, Position, ROWS, TARGET, VALUE_SLOTS, row_start};

/// For each pyramid position, every other position that directly or transitively covers it or is
/// covered by it.
const fn blocked() -> [u32; POSITIONS] {
    let mut below = [0u32; POSITIONS];
    let mut at = POSITIONS;
    while at > 0 {
        at -= 1;
        let (row, index) = (PLACES[at].0 as usize, PLACES[at].1 as usize);
        if row + 1 < ROWS {
            let child = row_start(row + 1) + index;
            below[at] = COVERS[at] | below[child] | below[child + 1];
        }
    }
    let mut table = below;
    let mut a = 0;
    while a < POSITIONS {
        let mut b = 0;
        while b < POSITIONS {
            if below[a] & (1 << b) != 0 {
                table[b] |= 1 << a;
            }
            b += 1;
        }
        a += 1;
    }
    table
}

const FIRST_BOTTOM_ROW: usize = row_start(ROWS - 1);

pub(super) const BLOCKED: [u32; POSITIONS] = blocked();

/// True when no card in `mask` sits below an empty slot above it (always true in reachable games).
/// When this holds, every slot in `BLOCKED[at]` that is still in `mask` is joined to `at` by a
/// chain of present cards, so neither can be free while the other remains.
fn is_closed_upwards(mask: u32) -> bool {
    (0..FIRST_BOTTOM_ROW).all(|at| mask & COVERS[at] == 0 || mask & (1 << at) != 0)
}

impl Position {
    /// True when no sequence of removals can reach a win from this position.
    pub(super) fn is_dead(&self) -> bool {
        let mut pyramid = [0u8; VALUE_SLOTS];
        let mut pyramid_mask = [0u32; VALUE_SLOTS];
        let mut talon = [0u8; VALUE_SLOTS];
        let mut remaining = self.mask;
        while remaining != 0 {
            let at = remaining.trailing_zeros() as usize;
            remaining &= remaining - 1;
            let value = usize::from(self.values[at]);
            pyramid[value] += 1;
            pyramid_mask[value] |= 1 << at;
        }
        for value in self.talon_values() {
            talon[usize::from(value)] += 1;
        }
        let unmatched = (1..TARGET).any(|v| {
            let (own, partner) = (usize::from(v), usize::from(TARGET - v));
            let own_table = pyramid[own] + talon[own];
            let partner_table = pyramid[partner] + talon[partner];
            pyramid[own] > partner_table || (self.classic && own_table != partner_table)
        });
        if unmatched {
            return true;
        }
        if !is_closed_upwards(self.mask) {
            return false;
        }
        let mut remaining = self.mask;
        while remaining != 0 {
            let at = remaining.trailing_zeros() as usize;
            remaining &= remaining - 1;
            let value = self.values[at];
            if value < TARGET {
                let partner = usize::from(TARGET - value);
                if talon[partner] == 0 && (pyramid_mask[partner] & !BLOCKED[at]) == 0 {
                    return true;
                }
            }
        }
        false
    }
}
