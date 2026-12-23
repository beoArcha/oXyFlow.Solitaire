//! Sound dead-position check for Pyramid (Relaxed and Classic).
//!
//! A position is dead when some non-king pyramid card has no partner (`13 - v`) in the talon and
//! every remaining pyramid partner either covers it or is covered by it (directly or transitively),
//! including when no partner remains on the table at all.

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
    /// True when some pyramid card cannot be paired with any partner left on the table.
    pub(super) fn is_dead(&self) -> bool {
        if self.mask == 0 || !is_closed_upwards(self.mask) {
            return false;
        }
        let talon_has = self.talon_value_bits();
        let pyramid_mask = self.pyramid_value_masks();
        let mut remaining = self.mask;
        while remaining != 0 {
            let at = remaining.trailing_zeros() as usize;
            remaining &= remaining - 1;
            let value = self.values[at];
            if value < TARGET {
                let partner = usize::from(TARGET - value);
                let has_talon = talon_has & (1u16 << partner) != 0;
                if !has_talon && (pyramid_mask[partner] & !BLOCKED[at]) == 0 {
                    return true;
                }
            }
        }
        false
    }

    fn talon_value_bits(&self) -> u16 {
        let mut bits = 0u16;
        for value in self.talon_values() {
            bits |= 1u16 << value;
        }
        bits
    }

    fn pyramid_value_masks(&self) -> [u32; VALUE_SLOTS] {
        let mut masks = [0u32; VALUE_SLOTS];
        let mut remaining = self.mask;
        while remaining != 0 {
            let at = remaining.trailing_zeros() as usize;
            remaining &= remaining - 1;
            masks[usize::from(self.values[at])] |= 1 << at;
        }
        masks
    }
}
