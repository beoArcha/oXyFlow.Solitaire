//! Search for 2- and 4-suit Spider. Because moves are pruned, the plan returns `PrunedSearched`
//! and cannot build `Outcome::Exhausted`; only the shared dead-root gate in `search::run_pruned`
//! can prove a position unwinnable.

use super::layout::Layout;
use super::position::Position;
use crate::moves::Move;
use crate::solver_models::search::{
    BeamConfig, Hooks, PrunedOutcome, PrunedSearched, StateCodec, WeightedConfig, beam_search,
    weighted_best_first_search,
};

const PHASE1_CAP: u64 = 15_000;
const PHASE1: WeightedConfig = WeightedConfig {
    g_weight: 4,
    children: 8,
};
const PHASE2: BeamConfig<Position> = BeamConfig {
    width: 150,
    children: 7,
    stratum: same_stratum,
};
const PHASE3: BeamConfig<Position> = BeamConfig {
    width: 1000,
    children: 10,
    stratum: same_stratum,
};
/// The most positions the last phase may add. Weighted best-first stores every position (about
/// 130 bytes with its key and heap entry) while a beam keeps 16 bytes of history and key, so the
/// cap keeps the last phase within the memory the beams use.
const PHASE4_CAP: u64 = 120_000;
const PHASE4: WeightedConfig = WeightedConfig {
    g_weight: 7,
    children: 12,
};

fn same_stratum(_: &Position) -> u32 {
    0
}

/// Runs the four-phase pruned search; the root is settled and alive. It takes the columns for alike
/// even while the stock deals onto them: that can only miss a win, and keeps the search small.
pub(in crate::solver_models) fn search(
    root: &Position,
    prefix: &[Move],
    budget: u64,
    hooks: Hooks,
) -> PrunedSearched {
    let root = &root.with_columns_alike();
    let layout = Layout::of(root);
    search_with(root, prefix, layout.as_ref(), budget, hooks)
}

/// Runs the four-phase pruned search with `codec` (or whole positions); the root is settled and
/// alive.
pub(super) fn search_with<C: StateCodec<Position>>(
    root: &Position,
    prefix: &[Move],
    codec: Option<&C>,
    budget: u64,
    hooks: Hooks,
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
        hooks,
    );
    if is_final(&phase1, budget) {
        return phase1;
    }
    let phase2 = beam_search(root, prefix, codec, phase1.nodes, budget, PHASE2, hooks);
    if is_final(&phase2, budget) {
        return phase2;
    }
    let phase3 = beam_search(root, prefix, codec, phase2.nodes, budget, PHASE3, hooks);
    if is_final(&phase3, budget) {
        return phase3;
    }
    let limit = budget.min(phase3.nodes.saturating_add(PHASE4_CAP));
    weighted_best_first_search(root, prefix, codec, phase3.nodes, limit, PHASE4, hooks)
}

fn is_final(searched: &PrunedSearched, budget: u64) -> bool {
    matches!(
        searched.outcome,
        PrunedOutcome::Won(_) | PrunedOutcome::Stopped
    ) || searched.nodes >= budget
}
