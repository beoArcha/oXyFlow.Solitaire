//! Search for 2- and 4-suit Spider. Because moves are pruned, giving up always returns
//! `OutOfBudget` (`Unknown`), never `Exhausted`.

use super::layout::Layout;
use super::position::Position;
use crate::solver::search::{
    BeamConfig, Finisher, Outcome, Searched, Store, WeightedConfig, beam_search, solution,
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

fn same_stratum(_: &Position) -> u32 {
    0
}

pub(in crate::solver) fn search(start: &Position, budget: u64, finish: Finisher) -> Searched {
    let layout = Layout::of(start);
    search_with(start, layout.as_ref(), budget, finish)
}

pub(super) fn search_with<S: Store<Position>>(
    start: &Position,
    store: Option<&S>,
    budget: u64,
    finish: Finisher,
) -> Searched {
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
    let phase1 =
        weighted_best_first_search(start, store, 1, budget.min(PHASE1_CAP), PHASE1, finish);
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
    weighted_best_first_search(start, store, phase3.nodes, budget, PHASE4, finish)
}

fn is_final(searched: &Searched, budget: u64) -> bool {
    matches!(searched.outcome, Outcome::Won(_) | Outcome::Stopped) || searched.nodes >= budget
}
