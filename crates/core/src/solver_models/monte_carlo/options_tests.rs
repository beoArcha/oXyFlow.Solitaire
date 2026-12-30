//! Tests of `monte_carlo_auto_close`: the checks of the default rules once more with gaps that
//! close by themselves, what no longer holds there, and that the two values never share an answer.

use super::layout::Layout;
use super::position::Position;
use super::reference_tests::{
    CLASSIC_AUTO_CLOSE, CLASSIC_AUTO_CLOSE_VERDICTS, CLASSIC_RULES, RuleSet, THIRTEENS_AUTO_CLOSE,
    THIRTEENS_AUTO_CLOSE_VERDICTS, THIRTEENS_RULES,
};
use super::steps::Step;
use super::tests::{
    COMPARE_BUDGET, build_piles, check_all_200_pinned_seeds, check_direct_and_replay,
    check_mid_game_positions,
};
use crate::card::Rank;
use crate::pile::PileSnapshot;
use crate::solver_models::search::{Model, Outcome, StateCodec, StepBuf, Strategy, run};
use crate::solver_models::tests::{CodecContract, NO_HOOKS, Picks, Tally};

fn model_wins(position: &Position) -> bool {
    match run(Strategy::DepthFirst, position, COMPARE_BUDGET, NO_HOOKS).outcome {
        Outcome::Won(_) => true,
        Outcome::Exhausted(_) => false,
        Outcome::OutOfBudget | Outcome::Stopped => panic!("no verdict"),
    }
}

/// The reference and the model agree that `piles` can be won, or not.
fn assert_winnable(set: RuleSet, piles: &[PileSnapshot], expected: bool) {
    assert_eq!(set.reference(piles, 50_000), Some(expected), "reference");
    let position = set.position(piles);
    assert!(!(expected && position.is_dead()), "false dead");
    assert_eq!(model_wins(&position), expected, "model");
}

#[test]
fn auto_close_steps_and_replay_match_engine_on_random_games() {
    check_direct_and_replay(CLASSIC_AUTO_CLOSE);
    check_direct_and_replay(THIRTEENS_AUTO_CLOSE);
}

/// Gaps that close at once move the cards after every pair, so a pair further up may appear only
/// after one further down has gone: `A Q Q A` needs the queens first.
#[test]
fn no_order_of_pairs_may_be_fixed_when_gaps_close_by_themselves() {
    let ranks = [Rank::Ace, Rank::Queen, Rank::Queen, Rank::Ace];
    let grid: Vec<(usize, Rank)> = ranks.into_iter().enumerate().collect();
    let piles = build_piles(&grid, &[]);
    assert_winnable(CLASSIC_AUTO_CLOSE, &piles, true);

    let mut position = CLASSIC_AUTO_CLOSE.position(&piles);
    let queens = Step::Remove {
        first: 1,
        second: 2,
    };
    position.apply(queens);
    let mut steps = StepBuf::new();
    position.steps(&mut steps);
    let aces = Step::Remove {
        first: 0,
        second: 1,
    };
    assert_eq!(steps.to_vec(), vec![aces]);
}

/// A free King cannot go at once here either: it keeps the later cards one place further on.
#[test]
fn removing_a_free_king_at_once_is_unsound_when_gaps_close_by_themselves() {
    let with_king = [
        Rank::Queen,
        Rank::Ten,
        Rank::Ace,
        Rank::Eight,
        Rank::King,
        Rank::Three,
        Rank::Five,
    ];
    for (keep_king, winnable) in [(true, true), (false, false)] {
        let ranks = with_king.into_iter();
        let grid: Vec<(usize, Rank)> = ranks
            .filter(|&rank| keep_king || rank != Rank::King)
            .enumerate()
            .collect();
        assert_winnable(THIRTEENS_AUTO_CLOSE, &build_piles(&grid, &[]), winnable);
    }
}

/// The first removal closes the gap of such a board, so `A _ A 2 2` is not lost although no step
/// closes gaps.
#[test]
fn a_gap_at_the_root_still_closes_after_the_first_pair() {
    let grid = [
        (0, Rank::Ace),
        (2, Rank::Ace),
        (3, Rank::Two),
        (4, Rank::Two),
    ];
    let piles = build_piles(&grid, &[]);
    assert!(!CLASSIC_AUTO_CLOSE.position(&piles).can_consolidate());
    assert_winnable(CLASSIC_AUTO_CLOSE, &piles, true);
}

#[test]
fn answers_and_keys_of_the_two_option_values_never_mix() {
    for (off, on, seed, wins) in [
        (CLASSIC_RULES, CLASSIC_AUTO_CLOSE, 126, [true, false]),
        (CLASSIC_RULES, CLASSIC_AUTO_CLOSE, 140, [true, false]),
        (THIRTEENS_RULES, THIRTEENS_AUTO_CLOSE, 0, [true, true]),
    ] {
        let [manual, automatic] = [off, on].map(|set| set.position(&set.deal(seed).piles()));
        assert_eq!(manual.occupied, automatic.occupied);
        assert_eq!(manual.remaining, automatic.remaining);
        assert_ne!(manual.key(), automatic.key());
        for (own, foreign) in [(&manual, &automatic), (&automatic, &manual)] {
            let own_layout = Layout::of(own).unwrap();
            let foreign_layout = Layout::of(foreign).unwrap();
            assert!(own_layout.encode(foreign).is_none());
            assert!(
                own_layout
                    .decode(&foreign_layout.encode(foreign).unwrap())
                    .is_none()
            );
        }
        assert_eq!([&manual, &automatic].map(model_wins), wins);
        assert_eq!([&automatic, &manual].map(model_wins), [wins[1], wins[0]]);
    }
}

#[test]
fn auto_close_layout_codec_round_trips_and_matches_whole_best_first() {
    let contract = CodecContract {
        codec_of: Layout::of,
        same: Position::same_exact,
    };
    for set in [CLASSIC_AUTO_CLOSE, THIRTEENS_AUTO_CLOSE] {
        let root = set.position(&set.deal(0).piles());
        let picks = Picks {
            steps: 60,
            choices: 4,
        };
        contract.check_walk(&root, 42, picks, |_, _| {});
        contract.assert_same_best_first(&root, 10_000, &format!("{set:?} seed 0"));
    }
}

#[test]
fn auto_close_mid_game_positions_agree_with_reference() {
    let least = Tally {
        won: 10,
        lost: 5,
        dead: 3,
    };
    check_mid_game_positions(CLASSIC_AUTO_CLOSE, 4, least);
    check_mid_game_positions(THIRTEENS_AUTO_CLOSE, 4, least);
}

#[test]
fn auto_close_all_200_pinned_seeds_match_reference() {
    check_all_200_pinned_seeds(
        CLASSIC_AUTO_CLOSE,
        &CLASSIC_AUTO_CLOSE_VERDICTS,
        11_135,
        853,
        true,
    );
    check_all_200_pinned_seeds(
        THIRTEENS_AUTO_CLOSE,
        &THIRTEENS_AUTO_CLOSE_VERDICTS,
        6_612,
        389,
        false,
    );
}

#[test]
fn thirteens_auto_close_pinned_unwinnable_full_deals_match_reference_and_node_counts() {
    for (seed, expected_nodes) in [(830u64, 1u64), (444, 9), (905, 14), (291, 154), (473, 383)] {
        let piles = THIRTEENS_AUTO_CLOSE.deal(seed).piles();
        let position = THIRTEENS_AUTO_CLOSE.position(&piles);
        let searched = run(Strategy::DepthFirst, &position, COMPARE_BUDGET, NO_HOOKS);
        assert!(
            matches!(searched.outcome, Outcome::Exhausted(_)),
            "Thirteens auto_close seed {seed}: expected unwinnable"
        );
        assert_eq!(
            searched.nodes, expected_nodes,
            "Thirteens auto_close seed {seed}: node count mismatch"
        );
        assert_eq!(
            THIRTEENS_AUTO_CLOSE.reference(&piles, 100_000),
            Some(false),
            "Thirteens auto_close seed {seed}: reference expected unwinnable"
        );
    }
}
