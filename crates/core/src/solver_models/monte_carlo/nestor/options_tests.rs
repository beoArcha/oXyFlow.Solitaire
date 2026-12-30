//! Tests of `nestor_reserve_row`: what a card that waits in the row changes in the dead test and in
//! settling, that the two values never share an answer, and the verdicts of 200 seeds.

use super::super::tests::{PinnedSpec, check_all_200_pinned_seeds_for};
use super::layout::Layout;
use super::model::settle_safe_pairs;
use super::position::Position;
use super::reference_tests::{
    NESTOR, NESTOR_RESERVE_ROW_VERDICTS, deal_nestor, options, reference,
};
use super::tests::{COMPARE_BUDGET, build_nestor_piles};
use crate::card::Rank;
use crate::pile::PileSnapshot;
use crate::solver_models::search::{Model, NoMoves, Outcome, StateCodec, Strategy, run};
use crate::solver_models::tests::{CodecContract, NO_HOOKS, Picks};

fn model_wins(position: &Position) -> bool {
    match run(Strategy::DepthFirst, position, COMPARE_BUDGET, NO_HOOKS).outcome {
        Outcome::Won(_) => true,
        Outcome::Exhausted(_) => false,
        Outcome::OutOfBudget | Outcome::Stopped => panic!("no verdict"),
    }
}

/// The verdicts of `piles` with an open reserve and with a reserve row. The dead test sees each
/// lost board of these tests at once.
fn assert_winnable(piles: &[PileSnapshot], expected: [bool; 2]) {
    for (reserve_row, expected) in [false, true].into_iter().zip(expected) {
        assert_eq!(reference(reserve_row, piles, 5_000), Some(expected));
        let position = Position::from_piles_with(reserve_row, piles).unwrap();
        assert_eq!(position.is_dead(), !expected, "row {reserve_row}");
        assert_eq!(model_wins(&position), expected, "row {reserve_row}");
    }
}

#[test]
fn a_card_that_waits_in_the_row_cannot_pair_with_the_open_one() {
    let sevens = [Some(Rank::Seven), Some(Rank::Seven)];
    assert_winnable(&build_nestor_piles(&[], &sevens), [true, false]);
}

#[test]
fn the_dead_test_uncovers_the_row_one_card_at_a_time() {
    let reserve = [Some(Rank::Ace), Some(Rank::Two)];
    let two_is_free = build_nestor_piles(&[&[Rank::Ace], &[Rank::Two]], &reserve);
    assert_winnable(&two_is_free, [true, true]);
    let two_is_covered = build_nestor_piles(&[&[Rank::Two, Rank::Ace]], &reserve);
    assert_winnable(&two_is_covered, [true, false]);
}

/// Pairing the two Sevens on the columns leaves the other two behind one another in the row, so a
/// rank with a card that waits is not settled.
#[test]
fn a_rank_that_waits_in_the_row_is_not_settled() {
    let sevens = [Some(Rank::Seven), Some(Rank::Seven)];
    let columns: [&[Rank]; 3] = [&[Rank::Eight, Rank::Seven], &[Rank::Seven], &[Rank::Eight]];
    let board = build_nestor_piles(&columns, &sevens);
    assert_winnable(&board, [true, true]);
    let after_columns = build_nestor_piles(&[&[Rank::Eight], &[], &[Rank::Eight]], &sevens);
    assert_winnable(&after_columns, [true, false]);

    for (reserve_row, settles) in [(false, true), (true, false)] {
        let mut position = Position::from_piles_with(reserve_row, &board).unwrap();
        settle_safe_pairs(&mut position, &mut NoMoves);
        assert_eq!(position.is_won(), settles);
        let untouched = Position::from_piles_with(reserve_row, &board).unwrap();
        assert_eq!(position.key() == untouched.key(), !settles);
    }
}

#[test]
fn answers_and_keys_of_the_two_option_values_never_mix() {
    let [open, row] = [false, true].map(|reserve_row| {
        let piles = deal_nestor(reserve_row, 1).piles();
        Position::from_piles_with(reserve_row, &piles).unwrap()
    });
    assert_eq!(open.heights, row.heights);
    assert_eq!(open.free_mask, row.free_mask);
    assert_ne!(open.key(), row.key());
    for (own, foreign) in [(&open, &row), (&row, &open)] {
        let layout = Layout::of(own).unwrap();
        assert!(layout.encode(foreign).is_none());
        assert!(layout.decode(&foreign.key()).is_none());
    }
    assert_eq!([&open, &row].map(model_wins), [true, false]);
    assert_eq!([&row, &open].map(model_wins), [false, true]);
}

#[test]
fn reserve_row_layout_codec_round_trips_and_matches_whole_best_first() {
    let contract = CodecContract {
        codec_of: Layout::of,
        same: Position::same_exact,
    };
    for seed in [4, 1] {
        let piles = deal_nestor(true, seed).piles();
        let root = Position::from_piles_with(true, &piles).unwrap();
        let picks = Picks {
            steps: 40,
            choices: 4,
        };
        contract.check_walk(&root, 42, picks, |_, _| {});
        contract.assert_same_best_first(&root, 10_000, &format!("reserve row seed {seed}"));
    }
}

#[test]
fn reserve_row_all_200_pinned_seeds_match_reference() {
    check_all_200_pinned_seeds_for(
        PinnedSpec {
            variant: NESTOR,
            options: options(true),
            dfs_total: 6_450,
            dfs_max: 149,
            require_root_dead: false,
            label: "Nestor reserve row",
        },
        &NESTOR_RESERVE_ROW_VERDICTS,
        |piles| Position::from_piles_with(true, piles).unwrap(),
    );
}
