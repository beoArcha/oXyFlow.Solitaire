//! Sound buried-card reachability closure dead test for Nestor.
//!
//! # Soundness proof
//!
//! Maintain simulated column heights `h_sim` (initially `pos.heights`) and a count `exposed[r]`
//! of cards of rank `r` that have become reachable so far (initially every open reserve card and
//! every current column top). Repeatedly pop any column top whose rank `r` satisfies
//! `exposed[r] >= 2` and add the newly uncovered card beneath it to `exposed`.
//!
//! By induction on the removal order of any winning move sequence `m_1, ..., m_L`, when pair
//! `(a_t, b_t)` of rank `r` is removed at step `t`, every card strictly above `a_t` and `b_t` was
//! already popped in steps `1..t-1`, so both distinct cards `a_t` and `b_t` are counted in
//! `exposed[r]` (`>= 2`). Because `exposed[r]` never decreases, the loop must pop every column
//! card of `(a_t, b_t)` before terminating. Hence every winnable position clears all columns
//! (`h_sim == [0; 8]`) and leaves every remaining reserve card with `exposed[r] >= 2`. If not, no
//! winning line exists.

use super::position::{COLUMNS, FREE_CARDS, Position, RANKS};

fn initial_exposed(pos: &Position) -> [u8; RANKS] {
    let mut exposed = [0u8; RANKS];
    for slot in 0..FREE_CARDS {
        if pos.free_mask & (1u8 << slot) != 0 {
            exposed[usize::from(pos.free[slot])] += 1;
        }
    }
    for col in 0..COLUMNS {
        let h = usize::from(pos.heights[col]);
        if h > 0 {
            exposed[usize::from(pos.columns[col][h - 1])] += 1;
        }
    }
    exposed
}

fn closure_pass(pos: &Position, h_sim: &mut [u8; COLUMNS], exposed: &mut [u8; RANKS]) -> bool {
    let mut progressed = false;
    for col in 0..COLUMNS {
        let h = usize::from(h_sim[col]);
        if h > 0 && exposed[usize::from(pos.columns[col][h - 1])] >= 2 {
            h_sim[col] -= 1;
            progressed = true;
            if h > 1 {
                exposed[usize::from(pos.columns[col][h - 2])] += 1;
            }
        }
    }
    progressed
}

/// Returns `true` when at least one remaining card can never reach a matching partner in any legal
/// continuation.
pub(super) fn is_dead(pos: &Position) -> bool {
    if pos.is_won() {
        return false;
    }
    let mut h_sim = pos.heights;
    let mut exposed = initial_exposed(pos);
    while closure_pass(pos, &mut h_sim, &mut exposed) {}
    if h_sim != [0; COLUMNS] {
        return true;
    }
    (0..FREE_CARDS)
        .any(|slot| pos.free_mask & (1u8 << slot) != 0 && exposed[usize::from(pos.free[slot])] < 2)
}
