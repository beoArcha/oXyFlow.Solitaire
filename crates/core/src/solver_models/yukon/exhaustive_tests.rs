//! The verdicts of the model judged by the oracle of `tests/oracle.rs` with the naive rules of
//! `tests/naive.rs`.

use super::Position;
use super::tests::{DECK, FAMILY};
use crate::game::{Variant, YukonRules};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::face::Face;
use crate::solver_models::search::{Outcome, Strategy, run};
use crate::solver_models::tests::{
    Claim, NO_HOOKS, Naive, NaiveRules, Tally, cards, check_naive_rules, foundations, pile,
    random_position,
};

const RANDOM_POSITIONS: u64 = 500;
/// Whole foundations come back when a rule builds in suit or on three suits, so a position with no
/// way out can be too large for the naive search and is left out.
const NAIVE_LIMIT: usize = 1_000;
const LEAST: Tally = Tally {
    won: 400,
    lost: 5,
    dead: 0,
};
const MODEL_BUDGET: u64 = 1_000_000;

fn fits(rules: YukonRules) -> impl Fn(Face, Face) -> bool {
    let deck = cards(&(0..DECK).collect::<Vec<Face>>());
    move |top, card| {
        rules
            .build()
            .fits(deck[usize::from(top)], deck[usize::from(card)])
    }
}

fn naive_rules(fits: &dyn Fn(Face, Face) -> bool) -> NaiveRules<'_> {
    NaiveRules {
        fits,
        draw: 1,
        redeals: false,
    }
}

fn naive_can_win(rules: YukonRules, piles: &[PileSnapshot]) -> Option<bool> {
    Naive::from_piles(piles).can_win(naive_rules(&fits(rules)), NAIVE_LIMIT)
}

fn searched(rules: YukonRules, piles: &[PileSnapshot]) -> (Position, Outcome) {
    let position = Position::from_piles(rules, piles).unwrap();
    let outcome = run(Strategy::BestFirst, &position, MODEL_BUDGET, NO_HOOKS).outcome;
    (position, outcome)
}

#[test]
fn the_naive_rules_are_the_engine_rules() {
    for rules in FAMILY {
        check_naive_rules(Variant::Yukon(rules), naive_rules(&fits(rules)));
    }
}

fn agrees_with_the_naive_search(rules: YukonRules) {
    let has_stock = rules == YukonRules::Australian;
    let mut tally = Tally::default();
    for seed in 0..RANDOM_POSITIONS {
        let piles = random_position(seed, has_stock, <[Face]>::len);
        let Some(truth) = naive_can_win(rules, &piles) else {
            continue;
        };
        let (position, outcome) = searched(rules, &piles);
        tally.judge_model(&format!("{rules:?} {seed}"), truth, &position, &outcome);
    }
    tally.assert_at_least(LEAST, &format!("{rules:?}"));
}

#[test]
fn the_model_agrees_with_the_naive_search_on_random_small_classic_positions() {
    agrees_with_the_naive_search(YukonRules::Classic);
}

#[test]
fn the_model_agrees_with_the_naive_search_on_random_small_russian_positions() {
    agrees_with_the_naive_search(YukonRules::Russian);
}

#[test]
fn the_model_agrees_with_the_naive_search_on_random_small_alaska_positions() {
    agrees_with_the_naive_search(YukonRules::Alaska);
}

#[test]
fn the_model_agrees_with_the_naive_search_on_random_small_moosehide_positions() {
    agrees_with_the_naive_search(YukonRules::Moosehide);
}

#[test]
fn the_model_agrees_with_the_naive_search_on_random_small_australian_positions() {
    agrees_with_the_naive_search(YukonRules::Australian);
}

/// The queen of spades is on top and both red jacks are home, but the ten of clubs can only leave
/// the cards below it over a red jack taken back from its foundation onto that queen.
#[track_caller]
fn assert_the_queen_stays_out(clubs_home: u8, down: &str, up: &str, under_the_queen: &str) {
    let mut piles = foundations([clubs_home, 11, 11, 11]);
    piles.push(pile(PileRef::Tableau(0), down, up));
    piles.push(pile(PileRef::Tableau(1), under_the_queen, "QS"));
    assert_eq!(naive_can_win(YukonRules::Classic, &piles), Some(true));
    let (_, outcome) = searched(YukonRules::Classic, &piles);
    assert_eq!(outcome.can_win(), Some(true));
}

#[test]
fn a_card_a_returning_foundation_card_needs_as_a_base_stays_out() {
    assert_the_queen_stays_out(8, "QC KH KD QH QD KS KC 9C", "10C", "JC");
}

/// The ten of clubs is next on its foundation but cannot go there from under the jack.
#[test]
fn a_base_for_a_card_that_lies_under_others_stays_out() {
    assert_the_queen_stays_out(9, "QC KH KD QH QD KS KC", "10C JC", "");
}
