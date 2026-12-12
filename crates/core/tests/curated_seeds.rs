//! Every curated seed is proven winnable within [`PROOF_BUDGET_FACTOR`] times the default budget, and
//! its move list wins the deal when replayed. Solving every curated deal is slow, so it runs in
//! release only.

use oxysol_core::curated::{Difficulty, seeds};
use oxysol_core::solver::{SolveBudget, Verdict, solve_report};
use oxysol_core::{Move, Variant, deal};

/// The table keeps the deals the solver of its time proved at the default budget, and a later search
/// order can need more for one of them. Since P6-14 that is Klondike draw 3, seed 22: 3.3 million
/// positions, 33 times the default.
const PROOF_BUDGET_FACTOR: u64 = 40;

fn proof_budget(variant: Variant) -> SolveBudget {
    SolveBudget::nodes(PROOF_BUDGET_FACTOR * SolveBudget::default_for(variant).nodes)
}

fn winning_moves(verdict: Verdict) -> Option<Vec<Move>> {
    match verdict {
        Verdict::Winnable { moves } => Some(moves),
        Verdict::Unwinnable | Verdict::Unknown => None,
    }
}

#[test]
#[ignore = "slow in debug: solves every curated deal; release run about 40 s"]
fn every_curated_seed_is_winnable_and_replays() {
    for variant in Variant::ALL {
        for level in Difficulty::ALL {
            for &seed in seeds(variant, level) {
                let report = solve_report(variant, seed, proof_budget(variant));
                let moves = winning_moves(report.verdict);
                assert!(
                    moves.is_some(),
                    "{variant:?} {level:?} seed {seed} is not proven winnable"
                );
                let mut game = deal(variant, seed);
                for mv in moves.unwrap_or_default() {
                    assert_eq!(game.apply(mv), Ok(()), "{variant:?} seed {seed}");
                }
                assert!(
                    game.is_won(),
                    "{variant:?} {level:?} seed {seed} does not win"
                );
            }
        }
    }
}
