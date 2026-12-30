//! Dead-position and reachable-set soundness tests for Monte Carlo Classic, with helpers shared by
//! Thirteens.

use super::grid::GRID_SIZE;
use super::position::Position;
use super::reference_tests::{
    CLASSIC_AUTO_CLOSE, CLASSIC_RULES, ReferenceTable, RuleSet, search_reference,
};
use super::steps::Step;
use super::tests::{COMPARE_BUDGET, build_piles, constructed_board, place_full_grid_with_gaps};
use crate::card::Rank;
use crate::game::MonteCarloRules;
use crate::pile::PileSnapshot;
use crate::rng::SplitMix64;
use crate::solver_models::search::{Model, Outcome, StepBuf, Strategy, run, run_best_first_table};
use crate::solver_models::tests::{NO_HOOKS, Tally};
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

const CONSTRUCTED_BOARDS: u64 = 500;
const FULL_GRID_STOCK_BOARDS: u64 = 200;

#[derive(Clone, Copy, Debug)]
pub(super) enum Order {
    Bfs,
    Dfs,
    ReverseDfs,
}

pub(super) fn piles_from_indices(
    grid: &[Option<usize>; GRID_SIZE],
    draw_order_stock: &[usize],
) -> Vec<PileSnapshot> {
    let grid_cards: Vec<(usize, Rank)> = grid
        .iter()
        .enumerate()
        .filter_map(|(slot, &idx)| idx.map(|r| (slot, Rank::ALL[r])))
        .collect();
    let stock_cards: Vec<Rank> = draw_order_stock
        .iter()
        .rev()
        .map(|&r| Rank::ALL[r])
        .collect();
    build_piles(&grid_cards, &stock_cards)
}

fn assert_dead_matches_reference(piles: &[PileSnapshot], label: &str) {
    assert!(
        search_reference(ReferenceTable::from_piles(piles), 5_000)
            .0
            .unwrap()
            .is_err(),
        "{label}: expected reference unwinnable"
    );
    assert!(
        Position::from_piles(MonteCarloRules::Classic, piles)
            .unwrap()
            .is_dead(),
        "{label}: expected is_dead() == true"
    );
}

#[test]
fn dead_test_catches_packed_deadlock() {
    let piles = build_piles(
        &[
            (0, Rank::Ace),
            (1, Rank::Two),
            (2, Rank::Ace),
            (3, Rank::Two),
        ],
        &[],
    );
    assert_dead_matches_reference(&piles, "packed deadlock");
}

#[test]
fn dead_test_catches_post_close_deadlock() {
    let piles = build_piles(
        &[
            (0, Rank::Ace),
            (2, Rank::Two),
            (3, Rank::Ace),
            (4, Rank::Two),
        ],
        &[],
    );
    assert_dead_matches_reference(&piles, "post-close deadlock");
}

#[test]
fn dead_test_catches_interleaved_deadlock() {
    let piles = build_piles(
        &[
            (0, Rank::King),
            (1, Rank::King),
            (2, Rank::Ace),
            (3, Rank::Two),
            (4, Rank::Ace),
            (5, Rank::Two),
        ],
        &[],
    );
    assert_dead_matches_reference(&piles, "interleaved deadlock");
}

#[test]
fn dead_test_allows_shift_unwrap_win() {
    let piles = build_piles(
        &[
            (0, Rank::King),
            (1, Rank::King),
            (2, Rank::Three),
            (3, Rank::Three),
            (4, Rank::Ace),
            (5, Rank::Ace),
        ],
        &[],
    );
    assert!(
        search_reference(ReferenceTable::from_piles(&piles), 5_000)
            .0
            .unwrap()
            .is_ok()
    );
    let pos = Position::from_piles(MonteCarloRules::Classic, &piles).unwrap();
    assert!(!pos.is_dead());
    assert!(matches!(
        run(Strategy::DepthFirst, &pos, 1_000, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
}

#[test]
fn dead_test_catches_stock_entry_deadlock() {
    let mut grid = Vec::with_capacity(GRID_SIZE);
    let filler = [
        Rank::Two,
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
        Rank::King,
    ];
    grid.push((0, Rank::Ace));
    grid.push((1, Rank::Ace));
    for i in 2..GRID_SIZE {
        grid.push((i, filler[(i - 2) % filler.len()]));
    }
    let piles = build_piles(&grid, &[Rank::Ace, Rank::Ace]);
    assert_dead_matches_reference(&piles, "stock-entry deadlock");
}

#[test]
fn dead_test_allows_grid_entry_at_last_grid_slot() {
    let grid: [Option<usize>; GRID_SIZE] = [
        Some(11),
        Some(5),
        Some(3),
        Some(1),
        Some(10),
        Some(10),
        Some(9),
        Some(12),
        Some(2),
        Some(12),
        Some(0),
        Some(3),
        Some(5),
        Some(1),
        Some(3),
        Some(8),
        Some(9),
        Some(11),
        Some(0),
        Some(10),
        Some(11),
        Some(8),
        Some(10),
        Some(1),
        Some(2),
    ];
    let piles = piles_from_indices(&grid, &[1, 11, 3]);
    assert!(
        search_reference(ReferenceTable::from_piles(&piles), 50_000)
            .0
            .unwrap()
            .is_ok(),
        "board A must be winnable in reference"
    );
    let pos = Position::from_piles(MonteCarloRules::Classic, &piles).unwrap();
    assert!(!pos.is_dead(), "board A must not be marked dead");
    assert!(matches!(
        run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
}

#[test]
fn dead_test_allows_close_adj_at_last_grid_slot() {
    let grid: [Option<usize>; GRID_SIZE] = [
        Some(11),
        Some(1),
        Some(12),
        Some(7),
        Some(11),
        Some(5),
        Some(0),
        Some(5),
        Some(10),
        Some(9),
        Some(1),
        Some(2),
        Some(1),
        Some(2),
        Some(1),
        Some(9),
        Some(7),
        Some(0),
        Some(10),
        None,
        Some(0),
        Some(2),
        Some(12),
        Some(8),
        None,
    ];
    let piles = piles_from_indices(&grid, &[2, 0, 8]);
    assert!(
        search_reference(ReferenceTable::from_piles(&piles), 50_000)
            .0
            .unwrap()
            .is_ok(),
        "board B must be winnable in reference"
    );
    let pos = Position::from_piles(MonteCarloRules::Classic, &piles).unwrap();
    assert!(!pos.is_dead(), "board B must not be marked dead");
    assert!(matches!(
        run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
}

fn full_grid_stock_board(seed: u64) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed.wrapping_add(77_001));
    let mut deck = Vec::with_capacity(30);
    if seed.is_multiple_of(2) {
        let mut used = [2u8; 13];
        for &rank in &Rank::ALL {
            deck.push(rank);
            deck.push(rank);
        }
        let target = deck.len() + 2 * usize::try_from(rng.below(3)).unwrap();
        while deck.len() < target {
            let r = usize::try_from(rng.below(13)).unwrap();
            if used[r] < 4 {
                used[r] += 2;
                deck.push(Rank::ALL[r]);
                deck.push(Rank::ALL[r]);
            }
        }
    } else {
        let total_pairs = 13 + usize::try_from(rng.below(3)).unwrap();
        let mut used = [0u8; 13];
        while deck.len() < total_pairs * 2 {
            let r = usize::try_from(rng.below(13)).unwrap();
            if used[r] < 4 {
                used[r] += 2;
                deck.push(Rank::ALL[r]);
                deck.push(Rank::ALL[r]);
            }
        }
    }
    for i in (1..deck.len()).rev() {
        let j = usize::try_from(rng.below((i + 1) as u64)).unwrap();
        deck.swap(i, j);
    }
    place_full_grid_with_gaps(&deck, &mut rng)
}

/// Compares the dead test and the solver with the plain reference on the boards of `make`.
pub(super) fn check_full_grid_boards(
    set: RuleSet,
    make: impl Fn(u64) -> Vec<PileSnapshot>,
    least: Tally,
) {
    let mut tally = Tally::default();
    for seed in 0..FULL_GRID_STOCK_BOARDS {
        let piles = make(seed);
        let Some(truth) = set.reference(&piles, 50_000) else {
            continue;
        };
        let pos = set.position(&piles);
        let dfs = run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS);
        let ctx = format!("{set:?} full-grid stock seed {seed}");
        tally.judge_model(&ctx, truth, &pos, &dfs.outcome);
    }
    tally.assert_at_least(least, &format!("{set:?} full-grid with stock boards"));
}

#[test]
fn dead_test_and_solver_match_reference_on_full_grid_with_stock_boards() {
    for set in [CLASSIC_RULES, CLASSIC_AUTO_CLOSE] {
        check_full_grid_boards(
            set,
            full_grid_stock_board,
            Tally {
                won: 50,
                lost: 20,
                dead: 15,
            },
        );
    }
}

pub(super) fn reachable_positions(
    root: &Position,
    pruned: bool,
    filter_dead: bool,
    order: Order,
) -> (HashSet<u128>, usize) {
    if filter_dead && root.is_dead() {
        return (HashSet::new(), 0);
    }
    let mut seen = HashSet::from([root.key()]);
    let mut edges = 0usize;
    let mut steps = StepBuf::new();
    let mut frontier = VecDeque::from([root.clone()]);
    while let Some(pos) = match order {
        Order::Bfs => frontier.pop_front(),
        Order::Dfs | Order::ReverseDfs => frontier.pop_back(),
    } {
        if pruned {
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
            child.apply(step);
            if filter_dead && child.is_dead() {
                continue;
            }
            if seen.insert(child.key()) {
                frontier.push_back(child);
            }
        }
    }
    (seen, edges)
}

pub(super) fn full_graph_keys<S, K>(
    root: &S,
    key_of: impl Fn(&S) -> K,
    is_won: impl Fn(&S) -> bool,
    mut next_states: impl FnMut(&S, &mut Vec<S>),
) -> (HashSet<K>, HashSet<K>, usize)
where
    S: Clone,
    K: Copy + Eq + Hash,
{
    let root_key = key_of(root);
    let mut seen = HashSet::from([root_key]);
    let mut parents: HashMap<K, Vec<K>> = HashMap::new();
    let mut won_keys = Vec::new();
    let mut edges = 0usize;
    let mut children = Vec::new();
    let mut queue = VecDeque::from([root.clone()]);
    if is_won(root) {
        won_keys.push(root_key);
    }
    while let Some(pos) = queue.pop_front() {
        let parent_key = key_of(&pos);
        children.clear();
        next_states(&pos, &mut children);
        for child in children.drain(..) {
            edges += 1;
            let child_key = key_of(&child);
            parents.entry(child_key).or_default().push(parent_key);
            if seen.insert(child_key) {
                if is_won(&child) {
                    won_keys.push(child_key);
                }
                queue.push_back(child);
            }
        }
    }
    let mut winnable = HashSet::new();
    let mut back = VecDeque::new();
    for key in won_keys {
        if winnable.insert(key) {
            back.push_back(key);
        }
    }
    while let Some(key) = back.pop_front() {
        if let Some(preds) = parents.get(&key) {
            for &pred in preds {
                if winnable.insert(pred) {
                    back.push_back(pred);
                }
            }
        }
    }
    (seen, winnable, edges)
}

pub(super) fn full_graph_winnable_keys(root: &Position) -> (HashSet<u128>, HashSet<u128>, usize) {
    let mut steps = StepBuf::new();
    full_graph_keys(root, Position::key, Position::is_won, |pos, out| {
        pos.direct(&mut steps);
        for step in steps.iter() {
            let mut child = pos.clone();
            child.apply(step);
            out.push(child);
        }
    })
}

pub(super) fn check_reachable_and_winnable(
    set: RuleSet,
    make: impl Fn(u64) -> Vec<PileSnapshot>,
    min_dropped_dead: usize,
) {
    let mut full_edges = 0usize;
    let mut pruned_edges = 0usize;
    let mut total_states = 0usize;
    let mut total_winnable = 0usize;
    let mut dropped_dead = 0usize;
    for seed in 0..120u64 {
        let piles = make(seed);
        let root = set.position(&piles);
        let (full, winnable, f_edges) = full_graph_winnable_keys(&root);
        full_edges += f_edges;
        total_states += full.len();
        total_winnable += winnable.len();
        for order in [Order::Bfs, Order::Dfs, Order::ReverseDfs] {
            let (pruned, p_edges) = reachable_positions(&root, true, false, order);
            assert_eq!(
                pruned, full,
                "{set:?} reachable set mismatch on seed {seed}, order {order:?}"
            );
            let (live, _) = reachable_positions(&root, true, true, order);
            assert!(
                winnable.is_subset(&live),
                "{set:?} winnable state dropped with is_dead on seed {seed}, order {order:?}"
            );
            assert!(
                live.is_subset(&full),
                "{set:?} spurious state reached with is_dead on seed {seed}, order {order:?}"
            );
            if matches!(order, Order::Bfs) {
                pruned_edges += p_edges;
                dropped_dead += full.len() - live.len();
            }
        }
    }
    assert!(total_states > 1_000, "too few states: {total_states}");
    assert!(
        total_winnable > 100,
        "too few winnable states: {total_winnable}"
    );
    assert!(
        dropped_dead > min_dropped_dead,
        "{set:?} is_dead dropped too few states: {dropped_dead}"
    );
    assert!(
        set.auto_close || pruned_edges < full_edges,
        "pruning did not reduce edges: {pruned_edges} vs {full_edges}"
    );
}

pub(super) fn check_constructed_boards(
    set: RuleSet,
    make: impl Fn(u64) -> Vec<PileSnapshot>,
    least: Tally,
) {
    let mut dfs_tally = Tally::default();
    let mut bfs_tally = Tally::default();
    for seed in 0..CONSTRUCTED_BOARDS {
        let piles = make(seed);
        let Some(truth) = set.reference(&piles, 50_000) else {
            continue;
        };
        let pos = set.position(&piles);
        let dfs = run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS);
        let bfs = run_best_first_table(&pos, COMPARE_BUDGET, NO_HOOKS);
        let ctx = format!("{set:?} constructed seed {seed}");
        dfs_tally.judge_model(&ctx, truth, &pos, &dfs.outcome);
        bfs_tally.judge_model(&ctx, truth, &pos, &bfs.outcome);
    }
    dfs_tally.assert_at_least(least, &format!("{set:?} DFS constructed boards"));
    bfs_tally.assert_at_least(least, &format!("{set:?} BFS constructed boards"));
}

#[test]
fn pruned_search_reaches_exact_same_positions_and_all_winnable_states_with_dead_filter() {
    for set in [CLASSIC_RULES, CLASSIC_AUTO_CLOSE] {
        check_reachable_and_winnable(set, |seed| constructed_board(seed + 1000, 2, 3, 3), 100);
    }
}

#[test]
fn dead_test_and_solvers_match_reference_on_small_constructed_boards() {
    for set in [CLASSIC_RULES, CLASSIC_AUTO_CLOSE] {
        check_constructed_boards(
            set,
            |seed| constructed_board(seed, 3, 4, 3),
            Tally {
                won: 100,
                lost: 50,
                dead: 25,
            },
        );
    }
}
