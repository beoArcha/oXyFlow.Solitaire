//! The verdicts of the model checked against the naive search of `tests/naive.rs`.

use super::Position;
use crate::game::{DrawCount, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::face::{Face, fits_alternating};
use crate::solver::search::{Outcome, Strategy, run};
use crate::solver::tests::{
    Naive, NaiveRules, check_naive_rules, foundations, no_finish, pile, random_position,
};

const RANDOM_POSITIONS: u64 = 1_000;
const LEAST_OF_EACH_VERDICT: u32 = 50;
const NAIVE_LIMIT: usize = 1_000_000;
const MODEL_BUDGET: u64 = 1_000_000;

fn model_can_win(draw: DrawCount, piles: &[PileSnapshot]) -> bool {
    let position = Position::from_piles(draw, piles).unwrap();
    match run(Strategy::DepthFirst, &position, MODEL_BUDGET, &no_finish).outcome {
        Outcome::Won(_) => true,
        Outcome::Exhausted => false,
        Outcome::OutOfBudget => panic!("the position is too large"),
    }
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
    let mut verdicts = [0_u32; 2];
    for draw in [DrawCount::One, DrawCount::Three] {
        for seed in 0..RANDOM_POSITIONS {
            let piles = random_position(seed, true, run_length);
            let expected = naive_can_win(draw, &piles);
            assert_eq!(model_can_win(draw, &piles), expected, "{draw:?} {seed}");
            verdicts[usize::from(expected)] += 1;
        }
    }
    assert!(
        verdicts.iter().all(|&count| count >= LEAST_OF_EACH_VERDICT),
        "{verdicts:?}"
    );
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
        assert!(model_can_win(draw, &piles), "{draw:?}");
    }
}
