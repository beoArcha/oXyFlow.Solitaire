//! Search for 2- and 4-suit Spider. Because moves are pruned, the plan returns `PrunedSearched`
//! and cannot build `Outcome::Exhausted`; only the shared dead-root gate in `search::run_pruned`
//! can prove a position unwinnable.

use super::layout::Layout;
use super::position::Position;
use crate::moves::Move;
use crate::solver::search::{
    BeamConfig, Finisher, PrunedOutcome, PrunedSearched, StateCodec, WeightedConfig, beam_search,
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

/// Runs the four-phase pruned search; the root is settled and alive.
pub(in crate::solver) fn search(
    root: &Position,
    prefix: &[Move],
    budget: u64,
    finish: Finisher,
) -> PrunedSearched {
    let layout = Layout::of(root);
    search_with(root, prefix, layout.as_ref(), budget, finish)
}

/// Runs the four-phase pruned search with `codec` (or whole positions); the root is settled and
/// alive.
pub(super) fn search_with<C: StateCodec<Position>>(
    root: &Position,
    prefix: &[Move],
    codec: Option<&C>,
    budget: u64,
    finish: Finisher,
) -> PrunedSearched {
    if budget <= 1 {
        return PrunedSearched {
            outcome: PrunedOutcome::OutOfBudget,
            nodes: budget.min(1),
        };
    }
    let phase1 = weighted_best_first_search(
        root,
        prefix,
        codec,
        1,
        budget.min(PHASE1_CAP),
        PHASE1,
        finish,
    );
    if is_final(&phase1, budget) {
        return phase1;
    }
    let phase2 = beam_search(root, prefix, codec, phase1.nodes, budget, PHASE2, finish);
    if is_final(&phase2, budget) {
        return phase2;
    }
    let phase3 = beam_search(root, prefix, codec, phase2.nodes, budget, PHASE3, finish);
    if is_final(&phase3, budget) {
        return phase3;
    }
    weighted_best_first_search(root, prefix, codec, phase3.nodes, budget, PHASE4, finish)
}

fn is_final(searched: &PrunedSearched, budget: u64) -> bool {
    matches!(
        searched.outcome,
        PrunedOutcome::Won(_) | PrunedOutcome::Stopped
    ) || searched.nodes >= budget
}
