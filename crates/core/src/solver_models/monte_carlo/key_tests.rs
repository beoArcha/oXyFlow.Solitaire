//! The key of a position against the plain table read from the engine: along random games of one
//! deal, two positions have one key if and only if their tables are equal.

use super::position::Position;
use super::reference_tests::{
    CLASSIC_AUTO_CLOSE, CLASSIC_RULES, RuleSet, THIRTEENS_AUTO_CLOSE, THIRTEENS_RULES,
};
use crate::rng::SplitMix64;
use crate::solver_models::search::{Model, StepBuf};
use std::collections::{HashMap, HashSet};

const DEALS: u64 = 4;
const GAMES_PER_DEAL: u64 = 400;

/// The number of tables that were reached with different cards of equal ranks left.
fn equal_tables_with_other_cards(set: RuleSet, seed: u64) -> usize {
    let root = set.position(&set.deal(seed).piles());
    let mut table_of = HashMap::new();
    let mut key_of = HashMap::new();
    let mut cards_of: HashMap<u128, HashSet<u64>> = HashMap::new();
    let mut rng = SplitMix64::new(seed);
    for _ in 0..GAMES_PER_DEAL {
        let mut game = set.deal(seed);
        let mut position = root.clone();
        loop {
            let table = set.table(&game.piles());
            let key = position.key();
            let context = format!("{set:?} seed {seed}");
            assert!(
                *table_of.entry(key).or_insert_with(|| table.clone()) == table,
                "{context}: one key for two tables"
            );
            assert_eq!(*key_of.entry(table).or_insert(key), key, "{context}");
            cards_of.entry(key).or_default().insert(position.remaining);
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let steps = steps.to_vec();
            if steps.is_empty() {
                break;
            }
            let step = steps[usize::try_from(rng.below(steps.len() as u64)).unwrap()];
            game.apply(position.engine_move(step)).unwrap();
            position.apply(step);
        }
    }
    cards_of.values().filter(|cards| cards.len() > 1).count()
}

#[test]
fn two_positions_have_one_key_exactly_when_their_tables_are_equal() {
    for set in [
        CLASSIC_RULES,
        THIRTEENS_RULES,
        CLASSIC_AUTO_CLOSE,
        THIRTEENS_AUTO_CLOSE,
    ] {
        let equal: usize = (0..DEALS)
            .map(|seed| equal_tables_with_other_cards(set, seed))
            .sum();
        assert!(equal > 0, "{set:?}: equal ranks never made one table");
    }
}

#[test]
fn the_key_of_a_deal_holds_all_its_cards() {
    let root: Position = CLASSIC_RULES.position(&CLASSIC_RULES.deal(0).piles());
    let key = root.key();
    assert_eq!(key & u128::from(u64::MAX >> 12), u128::from(root.remaining));
}

#[test]
fn equal_tables_keep_one_key_from_a_mid_game_root_with_gaps() {
    let mut game = CLASSIC_RULES.deal(0);
    let first_pair = game
        .legal_moves()
        .into_iter()
        .find(|mv| matches!(mv, crate::moves::Move::Remove { .. }))
        .unwrap();
    game.apply(first_pair).unwrap();
    let root = CLASSIC_RULES.position(&game.piles());
    assert!(root.has_unpacked_grid());
    let mut table_of = HashMap::new();
    let mut key_of = HashMap::new();
    let mut rng = SplitMix64::new(99);
    for _ in 0..GAMES_PER_DEAL {
        let mut played = game.fork();
        let mut position = root.clone();
        loop {
            let table = CLASSIC_RULES.table(&played.piles());
            let key = position.key();
            assert!(*table_of.entry(key).or_insert_with(|| table.clone()) == table);
            assert_eq!(*key_of.entry(table).or_insert(key), key);
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let steps = steps.to_vec();
            if steps.is_empty() {
                break;
            }
            let step = steps[usize::try_from(rng.below(steps.len() as u64)).unwrap()];
            played.apply(position.engine_move(step)).unwrap();
            position.apply(step);
        }
    }
}
