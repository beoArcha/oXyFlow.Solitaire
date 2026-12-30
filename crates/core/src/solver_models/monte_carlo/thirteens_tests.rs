//! Unit, soundness, dead-test, reachable-set, and 200-seed reference-comparison tests for Monte
//! Carlo Thirteens.

use super::dead_tests::{
    check_constructed_boards, check_reachable_and_winnable, piles_from_indices,
};
use super::grid::{GRID_SIZE, THIRTEEN_RANK_SUM};
use super::layout::Layout;
use super::position::Position;
use super::reference_tests::{ReferenceTable, THIRTEENS, THIRTEENS_VERDICTS, search_reference};
use super::tests::{
    COMPARE_BUDGET, build_piles, check_all_200_pinned_seeds, check_direct_and_replay,
    check_mid_game_positions, place_full_grid_with_gaps, shuffle_and_deal_small,
};
use crate::card::Rank;
use crate::game::{MonteCarloRules, deal};
use crate::pile::PileSnapshot;
use crate::rng::SplitMix64;
use crate::solver_models::search::{Model, Outcome, Strategy, run};
use crate::solver_models::tests::{CodecContract, NO_HOOKS, Picks, Tally};

const CONSTRUCTED_BOARDS: u64 = 500;
const FULL_GRID_STOCK_BOARDS: u64 = 200;

fn thirteens_pos(piles: &[PileSnapshot]) -> Position {
    Position::from_piles(MonteCarloRules::Thirteens, piles).unwrap()
}

fn constructed_thirteens_board(seed: u64, pair_min: usize, king_max: u64) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed.wrapping_add(5000));
    let pair_count = pair_min + usize::try_from(rng.below(4)).unwrap();
    let king_count = usize::try_from(rng.below(king_max + 1)).unwrap();
    let mut used = [0u8; 13];
    let mut deck = Vec::with_capacity(pair_count * 2 + king_count);
    while deck.len() < pair_count * 2 {
        let low = usize::try_from(rng.below(6)).unwrap();
        let high = usize::from(THIRTEEN_RANK_SUM) - low;
        if used[low] < 4 && used[high] < 4 {
            used[low] += 1;
            used[high] += 1;
            deck.push(Rank::ALL[low]);
            deck.push(Rank::ALL[high]);
        }
    }
    for _ in 0..king_count {
        deck.push(Rank::King);
    }
    shuffle_and_deal_small(&mut deck, 5, seed % 2 == 1, &mut rng)
}

fn full_grid_thirteens_stock_board(seed: u64) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed.wrapping_add(88_001));
    let mut used = [0u8; 13];
    let mut lows = Vec::new();
    let mut highs = Vec::new();
    let pair_count = 13 + usize::try_from(rng.below(3)).unwrap();
    while lows.len() < pair_count {
        let low = usize::try_from(rng.below(6)).unwrap();
        let high = usize::from(THIRTEEN_RANK_SUM) - low;
        if used[low] < 4 && used[high] < 4 {
            used[low] += 1;
            used[high] += 1;
            lows.push(Rank::ALL[low]);
            highs.push(Rank::ALL[high]);
        }
    }
    let king_count = if seed.is_multiple_of(3) {
        0
    } else {
        usize::try_from(rng.below(3)).unwrap()
    };
    let mut deck = Vec::with_capacity(pair_count * 2 + king_count);
    deck.extend_from_slice(&lows);
    deck.extend_from_slice(&highs);
    for _ in 0..king_count {
        deck.push(Rank::King);
    }
    if seed.is_multiple_of(2) {
        let swaps = 1 + usize::try_from(rng.below(5)).unwrap();
        for _ in 0..swaps {
            let a = usize::try_from(rng.below(deck.len() as u64)).unwrap();
            let b = usize::try_from(rng.below(deck.len() as u64)).unwrap();
            deck.swap(a, b);
        }
    } else {
        for i in (1..deck.len()).rev() {
            let j = usize::try_from(rng.below((i + 1) as u64)).unwrap();
            deck.swap(i, j);
        }
    }
    place_full_grid_with_gaps(&deck, &mut rng)
}

fn assert_winnable_not_dead(grid: &[Option<usize>; GRID_SIZE], stock: &[usize], label: &str) {
    let piles = piles_from_indices(grid, stock);
    assert!(
        search_reference(
            ReferenceTable::from_piles_for(MonteCarloRules::Thirteens, &piles),
            50_000,
        )
        .0
        .unwrap()
        .is_ok(),
        "{label}: must be winnable in reference"
    );
    let pos = thirteens_pos(&piles);
    assert!(!pos.is_dead(), "{label}: must not be marked dead");
    assert!(matches!(
        run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
}

#[test]
fn thirteens_direct_steps_and_apply_replay_match_engine_on_random_games() {
    check_direct_and_replay(THIRTEENS, MonteCarloRules::Thirteens);
}

#[test]
fn removing_a_free_king_at_once_is_unsound() {
    let grid = [
        (0, Rank::Four),
        (1, Rank::Nine),
        (2, Rank::Four),
        (3, Rank::Jack),
        (4, Rank::Five),
        (5, Rank::Two),
        (6, Rank::Nine),
        (7, Rank::King),
        (8, Rank::King),
    ];
    let stock = [Rank::Nine, Rank::Four, Rank::Eight];
    let full = build_piles(&grid, &stock);
    let settled = build_piles(&grid[..7], &stock);

    let full_ref = search_reference(
        ReferenceTable::from_piles_for(MonteCarloRules::Thirteens, &full),
        50_000,
    )
    .0
    .unwrap();
    let settled_ref = search_reference(
        ReferenceTable::from_piles_for(MonteCarloRules::Thirteens, &settled),
        50_000,
    )
    .0
    .unwrap();
    assert!(full_ref.is_ok(), "full board must be winnable");
    assert!(
        settled_ref.is_err(),
        "board after auto-removing free Kings must be unwinnable"
    );

    let pos = thirteens_pos(&full);
    assert!(!pos.is_dead());
    assert!(matches!(
        run(Strategy::DepthFirst, &pos, 5_000, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
    let settled_pos = thirteens_pos(&settled);
    assert!(matches!(
        run(Strategy::DepthFirst, &settled_pos, 5_000, NO_HOOKS).outcome,
        Outcome::Exhausted(_)
    ));
}

#[test]
fn thirteens_dead_test_allows_pair_grid_entry_at_last_grid_slot() {
    #[rustfmt::skip]
    let grid: [Option<usize>; GRID_SIZE] = [
        Some(11), Some(11), Some(8),  Some(11), Some(5),
        Some(10), Some(10), Some(7),  Some(10), Some(2),
        Some(7),  Some(0),  Some(6),  Some(0),  Some(0),
        Some(1),  Some(1),  Some(4),  Some(9),  Some(5),
        Some(6),  Some(9),  Some(12), Some(4),  Some(1),
    ];
    assert_winnable_not_dead(&grid, &[2, 3], "Thirteens board A");
}

#[test]
fn thirteens_dead_test_allows_pair_close_adj_at_last_grid_slot() {
    #[rustfmt::skip]
    let grid: [Option<usize>; GRID_SIZE] = [
        Some(11), Some(11), Some(8),  Some(11), Some(5),
        Some(10), Some(10), Some(7),  Some(10), Some(2),
        Some(7),  Some(0),  Some(6),  Some(0),  Some(0),
        Some(1),  Some(1),  Some(4),  Some(9),  Some(5),
        Some(6),  Some(9),  None,     Some(4),  Some(1),
    ];
    assert_winnable_not_dead(&grid, &[2, 3], "Thirteens board B");
}

#[test]
fn thirteens_dead_test_allows_king_grid_entry_at_last_grid_slot() {
    #[rustfmt::skip]
    let grid: [Option<usize>; GRID_SIZE] = [
        Some(9), Some(11), Some(11), Some(4),  Some(2),
        Some(7), Some(6),  Some(6),  Some(10), Some(3),
        Some(0), Some(2),  Some(0),  Some(2),  Some(0),
        Some(5), Some(5),  Some(1),  Some(8),  Some(7),
        Some(9), Some(5),  Some(9),  Some(11), Some(12),
    ];
    assert_winnable_not_dead(&grid, &[12, 4, 6], "Thirteens board C");
}

#[test]
fn thirteens_dead_test_allows_king_close_entry_at_last_grid_slot() {
    #[rustfmt::skip]
    let grid: [Option<usize>; GRID_SIZE] = [
        Some(9), Some(11), Some(11), Some(4),  Some(2),
        Some(7), Some(6),  Some(6),  Some(10), Some(3),
        Some(0), Some(2),  Some(0),  Some(2),  Some(0),
        Some(5), Some(5),  Some(1),  Some(8),  Some(7),
        Some(9), Some(5),  Some(9),  Some(11), None,
    ];
    assert_winnable_not_dead(&grid, &[12, 4, 6], "Thirteens board D");
}

#[test]
fn thirteens_pruned_search_reaches_exact_same_positions_and_all_winnable_states_with_dead_filter() {
    check_reachable_and_winnable(
        MonteCarloRules::Thirteens,
        |seed| constructed_thirteens_board(seed, 3, 2),
        50,
    );
}

#[test]
fn thirteens_dead_test_and_solvers_match_reference_on_small_constructed_boards() {
    check_constructed_boards(
        MonteCarloRules::Thirteens,
        CONSTRUCTED_BOARDS,
        |seed| constructed_thirteens_board(seed + 500, 3, 2),
        Tally {
            won: 100,
            lost: 40,
            dead: 20,
        },
    );
}

#[test]
fn thirteens_dead_test_and_solver_match_reference_on_full_grid_with_stock_boards() {
    let mut tally = Tally::default();
    for seed in 0..FULL_GRID_STOCK_BOARDS {
        let piles = full_grid_thirteens_stock_board(seed);
        let Some(ref_result) = search_reference(
            ReferenceTable::from_piles_for(MonteCarloRules::Thirteens, &piles),
            50_000,
        )
        .0
        else {
            continue;
        };
        let truth = ref_result.is_ok();
        let pos = thirteens_pos(&piles);
        let dfs = run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS);
        let ctx = format!("Thirteens full-grid stock seed {seed}");
        tally.judge_model(&ctx, truth, &pos, &dfs.outcome);
    }
    tally.assert_at_least(
        Tally {
            won: 50,
            lost: 5,
            dead: 3,
        },
        "Thirteens full-grid with stock boards",
    );
}

#[test]
fn thirteens_layout_codec_round_trips_and_matches_whole_best_first() {
    let contract = CodecContract {
        codec_of: Layout::of,
        same: Position::same_exact,
    };
    contract.check_random_games(THIRTEENS, |game| thirteens_pos(&game.piles()));
    let root = thirteens_pos(&deal(THIRTEENS, 0).piles());
    contract.check_walk(
        &root,
        42,
        Picks {
            steps: 60,
            choices: 4,
        },
        |_, _| {},
    );
    contract.assert_same_best_first(&root, 10_000, "Thirteens seed 0");
}

#[test]
fn thirteens_mid_game_positions_with_gaps_agree_with_reference() {
    check_mid_game_positions(
        THIRTEENS,
        MonteCarloRules::Thirteens,
        Tally {
            won: 10,
            lost: 5,
            dead: 3,
        },
    );
}

#[test]
fn thirteens_pinned_unwinnable_full_deals_match_reference_and_node_counts() {
    for (seed, expected_nodes) in [
        (830u64, 1u64),
        (444, 31),
        (905, 57),
        (291, 636),
        (473, 8_545),
    ] {
        let piles = deal(THIRTEENS, seed).piles();
        let pos = thirteens_pos(&piles);
        let searched = run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS);
        assert!(
            matches!(searched.outcome, Outcome::Exhausted(_)),
            "Thirteens seed {seed}: expected unwinnable"
        );
        assert_eq!(
            searched.nodes, expected_nodes,
            "Thirteens seed {seed}: node count mismatch"
        );
        if expected_nodes <= 1_000 {
            assert!(
                search_reference(
                    ReferenceTable::from_piles_for(MonteCarloRules::Thirteens, &piles),
                    100_000,
                )
                .0
                .unwrap()
                .is_err(),
                "Thirteens seed {seed}: reference expected unwinnable"
            );
        }
    }
}

#[test]
fn thirteens_all_200_pinned_seeds_match_reference_on_depth_first_and_best_first() {
    check_all_200_pinned_seeds(
        THIRTEENS,
        MonteCarloRules::Thirteens,
        &THIRTEENS_VERDICTS,
        17_613,
        8_529,
        false,
    );
}
