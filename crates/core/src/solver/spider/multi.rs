//! Search for 2- and 4-suit Spider:
//! 1. Fast weighted best-first (`PHASE1_CAP` nodes) for quick greedy wins.
//! 2. Fixed-width beam search (`PHASE2.width`) for breadth across deals.
//! 3. Wider beam search (`PHASE3.width`) if the first beam empties early.
//! 4. Exploratory weighted best-first for any remaining budget.
//!
//! Because moves are pruned, giving up always returns `OutOfBudget` (`Unknown`), never `Exhausted`.

use super::position::Position;
use crate::solver::search::{
    BeamConfig, Finisher, Outcome, Searched, WeightedConfig, beam_search, solution,
    weighted_best_first_search,
};

const PHASE1_CAP: u64 = 15_000;
const PHASE1: WeightedConfig = WeightedConfig {
    g_weight: 4,
    children: 8,
};
const PHASE2: BeamConfig<Position> = BeamConfig {
    width: 50,
    children: 5,
    stratum: same_stratum,
};
const PHASE3: BeamConfig<Position> = BeamConfig {
    width: 120,
    children: 7,
    stratum: same_stratum,
};
const PHASE4: WeightedConfig = WeightedConfig {
    g_weight: 7,
    children: 12,
};

/// One stratum: every position competes in the same beam, so each level keeps one width.
fn same_stratum(_: &Position) -> u32 {
    0
}

/// Runs the four phases on `start` up to `budget` generated positions.
pub(in crate::solver) fn search(start: &Position, budget: u64, finish: Finisher) -> Searched {
    if budget == 0 {
        return Searched {
            outcome: Outcome::OutOfBudget,
            nodes: 0,
        };
    }
    if let Some(moves) = solution(start, &[], &[], start, finish) {
        return Searched {
            outcome: Outcome::Won(moves),
            nodes: 1,
        };
    }
    if budget == 1 || start.is_dead() {
        return Searched {
            outcome: Outcome::OutOfBudget,
            nodes: 1,
        };
    }
    let phase1 = weighted_best_first_search(start, 1, budget.min(PHASE1_CAP), PHASE1, finish);
    if is_final(&phase1, budget) {
        return phase1;
    }
    let phase2 = beam_search(start, phase1.nodes, budget, PHASE2, finish);
    if is_final(&phase2, budget) {
        return phase2;
    }
    let phase3 = beam_search(start, phase2.nodes, budget, PHASE3, finish);
    if is_final(&phase3, budget) {
        return phase3;
    }
    weighted_best_first_search(start, phase3.nodes, budget, PHASE4, finish)
}

/// Whether a phase ended the search: it won, or it spent the whole budget.
fn is_final(searched: &Searched, budget: u64) -> bool {
    matches!(searched.outcome, Outcome::Won(_)) || searched.nodes >= budget
}
