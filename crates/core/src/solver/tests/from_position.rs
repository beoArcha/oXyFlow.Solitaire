//! The contract of `solve_from`: the same answers as `solve` on a fresh deal, a verified line from
//! a position along a won game, and `Unknown` when it cannot answer.

use super::api::WINNABLE;
use crate::game::{ScorpionRules, Variant, deal};
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver::{SolveBudget, Verdict, has_model, replays_to_win, solve, solve_from};
use std::collections::HashSet;

/// The first winnable deal of the pinned list for every variant with a model.
fn one_deal_per_variant() -> Vec<(Variant, u64)> {
    let mut seen = HashSet::new();
    let deals: Vec<_> = WINNABLE
        .into_iter()
        .filter(|&(variant, ..)| seen.insert(variant))
        .map(|(variant, seed, _)| (variant, seed))
        .collect();
    let modelled = Variant::ALL.into_iter().filter(|&v| has_model(v)).count();
    assert_eq!(deals.len(), modelled);
    deals
}

fn winning_line(variant: Variant, seed: u64) -> Vec<Move> {
    let Verdict::Winnable { moves } = solve(variant, seed, SolveBudget::default_for(variant))
    else {
        panic!("{variant:?} seed {seed} should be winnable");
    };
    moves
}

#[test]
fn from_no_moves_it_answers_as_solve_does() {
    for (variant, seed) in one_deal_per_variant() {
        for budget in [SolveBudget::nodes(20), SolveBudget::default_for(variant)] {
            assert_eq!(
                solve_from(variant, seed, &[], budget),
                solve(variant, seed, budget),
                "{variant:?} seed {seed}"
            );
        }
    }
}

#[test]
fn a_position_along_a_won_game_is_won_from_there() {
    for (variant, seed) in one_deal_per_variant() {
        let line = winning_line(variant, seed);
        for played in [1, line.len() / 2, line.len() - 3] {
            let played = &line[..played];
            let budget = SolveBudget::default_for(variant);
            let Verdict::Winnable { moves } = solve_from(variant, seed, played, budget) else {
                panic!(
                    "{variant:?} seed {seed} after {} moves should be winnable",
                    played.len()
                );
            };
            assert!(
                replays_to_win(variant, seed, played.iter().chain(&moves)),
                "{variant:?} seed {seed} after {} moves",
                played.len()
            );
        }
    }
}

#[test]
fn a_won_position_needs_no_moves() {
    for (variant, seed) in one_deal_per_variant() {
        let line = winning_line(variant, seed);
        assert_eq!(
            solve_from(variant, seed, &line, SolveBudget::nodes(0)),
            Verdict::Winnable { moves: Vec::new() },
            "{variant:?} seed {seed}"
        );
    }
}

#[test]
fn a_tiny_budget_gives_unknown() {
    for (variant, seed) in one_deal_per_variant() {
        let line = winning_line(variant, seed);
        assert_eq!(
            solve_from(variant, seed, &line[..1], SolveBudget::nodes(1)),
            Verdict::Unknown,
            "{variant:?} seed {seed}"
        );
    }
}

#[test]
fn a_move_that_is_not_legal_gives_unknown() {
    for (variant, seed) in one_deal_per_variant() {
        let nowhere = Move::Transfer {
            from: PileRef::Tableau(u8::MAX),
            to: PileRef::Tableau(u8::MAX),
            count: 1,
        };
        assert!(deal(variant, seed).apply(nowhere).is_err());
        assert_eq!(
            solve_from(variant, seed, &[nowhere], SolveBudget::default_for(variant)),
            Verdict::Unknown,
            "{variant:?} seed {seed}"
        );
    }
}

#[test]
fn scorpion_family_variants_solve_from_in_play_positions() {
    for rules in [
        ScorpionRules::Classic,
        ScorpionRules::Wasp,
        ScorpionRules::ThreeBlindMice,
    ] {
        let variant = Variant::Scorpion(rules);
        let seed = if rules == ScorpionRules::Wasp { 0 } else { 3 };
        let line = winning_line(variant, seed);
        let Verdict::Winnable { moves } =
            solve_from(variant, seed, &line[..1], SolveBudget::default_for(variant))
        else {
            panic!("{rules:?} seed {seed} should stay winnable after its first winning move");
        };
        assert!(replays_to_win(
            variant,
            seed,
            line[..1].iter().chain(&moves)
        ));
    }
}
