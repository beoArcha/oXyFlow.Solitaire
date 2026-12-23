//! The verdicts of the model judged by the oracle of `tests/oracle.rs` with the naive rules of
//! `tests/naive.rs`.

use super::{Position, search};
use crate::game::{DrawCount, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::face::{Face, fits_alternating};
use crate::solver_models::search::Outcome;
use crate::solver_models::tests::{
    Claim, NO_HOOKS, Naive, NaiveRules, Tally, check_naive_rules, foundations, pile,
    random_position,
};

const RANDOM_POSITIONS: u64 = 1_000;
const LEAST: Tally = Tally {
    won: 50,
    lost: 50,
    dead: 0,
};
const NAIVE_LIMIT: usize = 1_000_000;
const MODEL_BUDGET: u64 = 1_000_000;

fn searched(draw: DrawCount, piles: &[PileSnapshot]) -> (Position, Outcome) {
    let position = Position::from_piles(draw, piles).unwrap();
    let outcome = search(&position, MODEL_BUDGET, NO_HOOKS).outcome;
    (position, outcome)
}

fn naive_rules(draw: DrawCount) -> NaiveRules<'static> {
    NaiveRules {
        fits: &fits_alternating,
        draw: match draw {
            DrawCount::One => 1,
            DrawCount::Three => 3,
        },
        redeals: true,
    }
}

fn naive_can_win(draw: DrawCount, piles: &[PileSnapshot]) -> bool {
    Naive::from_piles(piles)
        .can_win(naive_rules(draw), NAIVE_LIMIT)
        .unwrap()
}

#[test]
fn the_naive_rules_are_the_engine_rules() {
    for draw in [DrawCount::One, DrawCount::Three] {
        check_naive_rules(Variant::Klondike(draw), naive_rules(draw));
    }
}

/// The length of the longest alternating run that ends the column.
fn run_length(column: &[Face]) -> usize {
    let fitting = |pair: &&[Face]| fits_alternating(pair[0], pair[1]);
    1 + column.windows(2).rev().take_while(fitting).count()
}

#[test]
fn the_model_agrees_with_the_naive_search_on_random_small_positions() {
    let mut tally = Tally::default();
    for draw in [DrawCount::One, DrawCount::Three] {
        for seed in 0..RANDOM_POSITIONS {
            let piles = random_position(seed, true, run_length);
            let truth = naive_can_win(draw, &piles);
            let (position, outcome) = searched(draw, &piles);
            tally.judge_model(&format!("{draw:?} {seed}"), truth, &position, &outcome);
        }
    }
    tally.assert_at_least(LEAST, "Klondike");
}

/// The queen of spades is on top and both red jacks are home, but the ten of clubs can only leave
/// the last face-down cards over a red jack taken back from its foundation onto that queen.
#[test]
fn a_card_a_returning_foundation_card_needs_as_a_base_stays_out() {
    let mut piles = foundations([8, 11, 11, 11]);
    let buried = "QC KH KD QH QD KS KC 9C";
    piles.push(pile(PileRef::Tableau(0), buried, "10C"));
    piles.push(pile(PileRef::Tableau(1), "JC", "QS"));
    for draw in [DrawCount::One, DrawCount::Three] {
        assert!(naive_can_win(draw, &piles), "{draw:?}");
        assert_eq!(searched(draw, &piles).1.can_win(), Some(true), "{draw:?}");
    }
}
