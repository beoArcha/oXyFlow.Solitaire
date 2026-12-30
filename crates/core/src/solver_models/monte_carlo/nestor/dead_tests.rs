//! Dead-position, safe-settling, counterexample, and reachable-set soundness tests for Nestor.

use super::super::dead_tests::{Order, full_graph_keys};
use super::super::reference_tests::search_reference;
use super::layout::Layout;
use super::model::settle_safe_pairs;
use super::position::Position;
use super::reference_tests::{NestorTable, reference};
use super::steps::Step;
use super::tests::{COMPARE_BUDGET, build_nestor_piles, constructed_nestor_board};
use crate::card::Rank;
use crate::pile::PileSnapshot;
use crate::solver_models::search::{
    Model, NoMoves, Outcome, StateCodec, StepBuf, Strategy, run, run_best_first_table,
};
use crate::solver_models::tests::{NO_HOOKS, Tally};
use std::collections::{HashSet, VecDeque};

const CONSTRUCTED_BOARDS: u64 = 500;

fn assert_dead_matches_reference(piles: &[PileSnapshot], label: &str) {
    assert!(
        search_reference(NestorTable::from_piles(piles), 5_000)
            .0
            .unwrap()
            .is_err(),
        "{label}: expected reference unwinnable"
    );
    assert!(
        Position::from_piles(piles).unwrap().is_dead(),
        "{label}: expected is_dead() == true"
    );
}

#[test]
fn dead_test_catches_no_matching_top_deadlock() {
    let piles = build_nestor_piles(
        &[
            &[Rank::Ace, Rank::Two],
            &[Rank::Two, Rank::Three],
            &[Rank::Three, Rank::Ace],
        ],
        &[],
    );
    assert_dead_matches_reference(&piles, "no matching top deadlock");
}

#[test]
fn dead_test_catches_buried_same_rank_stack_deadlock() {
    let piles = build_nestor_piles(&[&[Rank::Seven, Rank::Seven]], &[]);
    assert_dead_matches_reference(&piles, "buried same-rank stack");
}

#[test]
fn dead_test_catches_mutual_burial_deadlock() {
    let piles = build_nestor_piles(
        &[&[Rank::Eight, Rank::Seven], &[Rank::Seven, Rank::Eight]],
        &[],
    );
    assert_dead_matches_reference(&piles, "mutual burial deadlock");
}

#[test]
fn dead_test_catches_orphaned_reserve_card_after_clearing_columns() {
    let piles = build_nestor_piles(&[&[Rank::Ace], &[Rank::Ace]], &[Some(Rank::King)]);
    assert_dead_matches_reference(&piles, "orphaned reserve card");
}

#[test]
fn dead_test_allows_winnable_chain_uncover() {
    let piles = build_nestor_piles(
        &[
            &[Rank::Three, Rank::Two, Rank::Ace],
            &[Rank::Two, Rank::Ace],
            &[Rank::Three],
        ],
        &[],
    );
    assert!(
        search_reference(NestorTable::from_piles(&piles), 5_000)
            .0
            .unwrap()
            .is_ok()
    );
    let pos = Position::from_piles(&piles).unwrap();
    assert!(!pos.is_dead());
    assert!(matches!(
        run(Strategy::DepthFirst, &pos, 1_000, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
}

#[test]
fn settling_two_of_four_exposed_cards_is_unsound() {
    let full = build_nestor_piles(
        &[&[Rank::Eight, Rank::Seven], &[Rank::Seven, Rank::Eight]],
        &[Some(Rank::Seven), Some(Rank::Seven)],
    );
    let after_free_pair = build_nestor_piles(
        &[&[Rank::Eight, Rank::Seven], &[Rank::Seven, Rank::Eight]],
        &[],
    );
    assert!(
        search_reference(NestorTable::from_piles(&full), 5_000)
            .0
            .unwrap()
            .is_ok(),
        "full board must be winnable"
    );
    assert!(
        search_reference(NestorTable::from_piles(&after_free_pair), 5_000)
            .0
            .unwrap()
            .is_err(),
        "board after greedily pairing the two free Sevens must deadlock"
    );
    let pos = Position::from_piles(&full).unwrap();
    let mut settled = pos.clone();
    settle_safe_pairs(&mut settled, &mut NoMoves);
    assert_eq!(
        settled.key(),
        pos.key(),
        "safe settle must not touch 3-of-4 Sevens"
    );
    assert!(matches!(
        run(Strategy::DepthFirst, &pos, 1_000, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
}

#[test]
fn naive_min_first_pair_order_is_unsound_in_nestor() {
    let piles = build_nestor_piles(
        &[
            &[Rank::King, Rank::Seven],
            &[Rank::Ace, Rank::Seven],
            &[Rank::Seven, Rank::Eight],
            &[Rank::Ace, Rank::Eight],
        ],
        &[Some(Rank::King), Some(Rank::Seven)],
    );
    let full_win = search_reference(NestorTable::from_piles(&piles), 5_000)
        .0
        .unwrap()
        .is_ok();
    assert!(full_win, "board must be winnable");

    let root = Position::from_piles(&piles).unwrap();
    let mut seen = HashSet::from([(root.key(), 0u8)]);
    let mut queue = VecDeque::from([(root.clone(), 0u8)]);
    let mut steps = StepBuf::new();
    let mut min_first_won = false;
    while let Some((pos, min_first)) = queue.pop_front() {
        if pos.is_won() {
            min_first_won = true;
            break;
        }
        pos.direct(&mut steps);
        for step in steps.iter() {
            if step.first < min_first {
                continue;
            }
            let mut child = pos.clone();
            child.play_with(step, &mut NoMoves);
            let next_min = step.first + 1;
            if seen.insert((child.key(), next_min)) {
                queue.push_back((child, next_min));
            }
        }
    }
    assert!(
        !min_first_won,
        "expected naive min_first restriction to miss the win"
    );
    assert!(matches!(
        run(Strategy::DepthFirst, &root, 1_000, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
}

fn full_graph(root: &Position) -> (HashSet<u32>, HashSet<u32>, usize) {
    let mut steps = StepBuf::new();
    full_graph_keys(root, Position::key, Position::is_won, |pos, out| {
        pos.direct(&mut steps);
        for step in steps.iter() {
            let mut child = pos.clone();
            child.play_with(step, &mut NoMoves);
            out.push(child);
        }
    })
}

fn reachable_positions(
    root: &Position,
    use_model: bool,
    filter_dead: bool,
    order: Order,
) -> (HashSet<u32>, bool, usize) {
    let mut start = root.clone();
    if use_model {
        settle_safe_pairs(&mut start, &mut NoMoves);
    }
    if filter_dead && start.is_dead() {
        return (HashSet::new(), false, 0);
    }
    let mut seen = HashSet::from([start.key()]);
    let mut reached_win = start.is_won();
    let mut edges = 0usize;
    let mut steps = StepBuf::new();
    let mut frontier = VecDeque::from([start]);
    while let Some(pos) = match order {
        Order::Bfs => frontier.pop_front(),
        Order::Dfs | Order::ReverseDfs => frontier.pop_back(),
    } {
        if use_model {
            pos.steps(&mut steps);
        } else {
            pos.direct(&mut steps);
        }
        let list: Vec<Step> = match order {
            Order::ReverseDfs => steps.to_vec().into_iter().rev().collect(),
            Order::Bfs | Order::Dfs => steps.to_vec(),
        };
        for step in list {
            edges += 1;
            let mut child = pos.clone();
            if use_model {
                child.apply(step);
            } else {
                child.play_with(step, &mut NoMoves);
            }
            if filter_dead && child.is_dead() {
                continue;
            }
            if child.is_won() {
                reached_win = true;
            }
            if seen.insert(child.key()) {
                frontier.push_back(child);
            }
        }
    }
    (seen, reached_win, edges)
}

fn check_dead_filter_and_safe_settling(reserve_row: bool) {
    let mut total_states = 0usize;
    let mut total_winnable = 0usize;
    let mut dropped_dead = 0usize;
    let mut full_edges = 0usize;
    let mut model_edges = 0usize;
    for seed in 0..120u64 {
        let piles = constructed_nestor_board(seed + 2_000, 3, 3, 4);
        let root = Position::from_piles_with(reserve_row, &piles).unwrap();
        let (full, winnable, f_edges) = full_graph(&root);
        total_states += full.len();
        total_winnable += winnable.len();
        full_edges += f_edges;
        let root_winnable = winnable.contains(&root.key());

        let layout = Layout::of(&root).unwrap();
        for &key in &full {
            let state = layout.decode(&key).unwrap();
            assert_eq!(state.key(), key);
            let mut settled = state.clone();
            settle_safe_pairs(&mut settled, &mut NoMoves);
            assert!(
                full.contains(&settled.key()),
                "seed {seed}: settled state outside reachable graph"
            );
            assert_eq!(
                winnable.contains(&settled.key()),
                winnable.contains(&key),
                "seed {seed}: settle_safe_pairs changed winnability"
            );
            if winnable.contains(&key) {
                assert!(
                    !state.is_dead(),
                    "seed {seed}: false dead on winnable state"
                );
            }
        }

        for order in [Order::Bfs, Order::Dfs, Order::ReverseDfs] {
            let (live, live_won, _) = reachable_positions(&root, false, true, order);
            assert!(
                winnable.is_subset(&live),
                "seed {seed} {order:?}: is_dead dropped a winnable state"
            );
            assert!(live.is_subset(&full));
            assert_eq!(live_won, root_winnable);

            let (model_states, model_won, m_edges) = reachable_positions(&root, true, true, order);
            assert_eq!(
                model_won, root_winnable,
                "seed {seed} {order:?}: settled model verdict disagreed with full graph"
            );
            assert!(model_states.is_subset(&full));
            if matches!(order, Order::Bfs) {
                dropped_dead += full.len() - live.len();
                model_edges += m_edges;
            }
        }
    }
    assert!(total_states > 1_500, "too few states: {total_states}");
    assert!(
        total_winnable > 500,
        "too few winnable states: {total_winnable}"
    );
    assert!(
        dropped_dead > 200,
        "is_dead dropped too few states: {dropped_dead}"
    );
    assert!(
        model_edges < full_edges,
        "model did not reduce edges: {model_edges} vs {full_edges}"
    );
}

#[test]
fn dead_filter_and_safe_settling_preserve_winnable_states_across_orders() {
    check_dead_filter_and_safe_settling(false);
    check_dead_filter_and_safe_settling(true);
}

fn check_small_constructed_boards(reserve_row: bool) {
    let mut dfs_tally = Tally::default();
    let mut bfs_tally = Tally::default();
    for seed in 0..CONSTRUCTED_BOARDS {
        let piles = constructed_nestor_board(seed, 3, 4, 4);
        let Some(truth) = reference(reserve_row, &piles, 50_000) else {
            continue;
        };
        let pos = Position::from_piles_with(reserve_row, &piles).unwrap();
        let dfs = run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS);
        let bfs = run_best_first_table(&pos, COMPARE_BUDGET, NO_HOOKS);
        let ctx = format!("Nestor constructed seed {seed}, row {reserve_row}");
        dfs_tally.judge_model(&ctx, truth, &pos, &dfs.outcome);
        bfs_tally.judge_model(&ctx, truth, &pos, &bfs.outcome);
    }
    let least = Tally {
        won: 100,
        lost: 50,
        dead: 25,
    };
    dfs_tally.assert_at_least(least, "Nestor DFS constructed boards");
    bfs_tally.assert_at_least(least, "Nestor BFS constructed boards");
}

#[test]
fn dead_test_and_solvers_match_reference_on_small_constructed_boards() {
    check_small_constructed_boards(false);
    check_small_constructed_boards(true);
}
