//! Unit, contract, and reference-comparison tests for the Monte Carlo Classic solver model.

use super::layout::Layout;
use super::position::{ADJACENT_PAIR_COUNT, ADJACENT_PAIRS, GRID_SIZE, Position};
use super::reference_tests::{CLASSIC, CLASSIC_VERDICTS, ReferenceTable, search_reference};
use super::steps::Step;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::deal;
use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::rng::SplitMix64;
use crate::solver_models::search::{
    Model, Outcome, StepBuf, Strategy, run, run_best_first_table, run_stored,
};
use crate::solver_models::tests::{
    CodecContract, Faults, NO_HOOKS, Picks, advanced, same_moves, walk,
};
use std::collections::{HashSet, VecDeque};

const COMPARE_BUDGET: u64 = 100_000;
const CONSTRUCTED_BOARDS: u64 = 500;

fn make_card(id: u16, rank: Rank) -> TableCard {
    TableCard {
        card: Card {
            id: CardId(id),
            suit: Suit::Clubs,
            rank,
        },
        face_up: true,
    }
}

fn build_piles(grid: &[(usize, Rank)], stock: &[Rank]) -> Vec<PileSnapshot> {
    let mut id = 0u16;
    let stock_cards = stock
        .iter()
        .map(|&rank| {
            let mut tc = make_card(id, rank);
            tc.face_up = false;
            id += 1;
            tc
        })
        .collect();
    let mut piles = vec![
        PileSnapshot {
            pile: PileRef::Stock,
            cards: stock_cards,
        },
        PileSnapshot {
            pile: PileRef::Foundation(0),
            cards: Vec::new(),
        },
    ];
    let mut slots = [None; GRID_SIZE];
    for &(slot, rank) in grid {
        slots[slot] = Some(make_card(id, rank));
        id += 1;
    }
    for (slot, card) in slots.into_iter().enumerate() {
        piles.push(PileSnapshot {
            pile: PileRef::Tableau(u8::try_from(slot).unwrap()),
            cards: card.into_iter().collect(),
        });
    }
    piles
}

#[test]
fn direct_steps_equal_engine_legal_moves_on_random_games() {
    walk(CLASSIC, |game, seed, history| {
        let position = Position::from_piles(&game.piles()).unwrap();
        let mut steps = StepBuf::new();
        position.direct(&mut steps);
        let model = steps
            .iter()
            .map(|step| position.engine_move(step))
            .collect();
        same_moves(
            model,
            game.legal_moves(),
            &format!("seed {seed} after {} moves", history.len()),
        );
    });
}

#[test]
fn apply_and_replay_match_engine_on_random_games() {
    walk(CLASSIC, |game, seed, history| {
        let position = Position::from_piles(&game.piles()).unwrap();
        let mut steps = StepBuf::new();
        position.steps(&mut steps);
        for step in steps.iter() {
            let code = Position::pack_step(step).unwrap();
            assert_eq!(Position::unpack_step(code), Some(step));
            let mut hot = position.clone();
            hot.apply(step);
            let mut cold = position.clone();
            let mut moves = Vec::new();
            cold.replay(step, &mut moves);
            assert_eq!(hot.key(), cold.key(), "seed {seed} after {}", history.len());
            assert!(hot.same_exact(&cold));
            let next = advanced(game, &moves);
            assert_eq!(cold.is_won(), next.is_won());
            let from_engine = Position::from_piles(&next.piles()).unwrap();
            assert!(cold.same_state(&from_engine));
            let mut after_direct = StepBuf::new();
            cold.direct(&mut after_direct);
            let mut engine_direct = StepBuf::new();
            from_engine.direct(&mut engine_direct);
            assert_eq!(after_direct.to_vec(), engine_direct.to_vec());
        }
    });
}

#[test]
fn canonical_order_prunes_reordered_disjoint_pairs_and_keeps_overlapping_choices() {
    let piles = build_piles(
        &[
            (0, Rank::Ace),
            (1, Rank::Ace),
            (5, Rank::Two),
            (6, Rank::Two),
            (10, Rank::Three),
            (11, Rank::Three),
        ],
        &[],
    );
    let mut pos = Position::from_piles(&piles).unwrap();
    let mut steps = StepBuf::new();
    pos.steps(&mut steps);
    assert_eq!(
        steps.to_vec(),
        vec![
            Step::Remove {
                first: 0,
                second: 1,
            },
            Step::Remove {
                first: 5,
                second: 6,
            },
            Step::Remove {
                first: 10,
                second: 11,
            },
            Step::Close,
        ]
    );
    pos.apply(Step::Remove {
        first: 5,
        second: 6,
    });
    pos.steps(&mut steps);
    assert_eq!(
        steps.to_vec(),
        vec![
            Step::Remove {
                first: 10,
                second: 11,
            },
            Step::Close,
        ]
    );
    pos.apply(Step::Close);
    pos.steps(&mut steps);
    assert_eq!(
        steps.to_vec(),
        vec![
            Step::Remove {
                first: 0,
                second: 1,
            },
            Step::Remove {
                first: 2,
                second: 3,
            },
        ]
    );

    let overlap = build_piles(&[(0, Rank::Seven), (1, Rank::Seven), (2, Rank::Seven)], &[]);
    let overlap_pos = Position::from_piles(&overlap).unwrap();
    overlap_pos.steps(&mut steps);
    assert_eq!(
        steps.to_vec(),
        vec![
            Step::Remove {
                first: 0,
                second: 1,
            },
            Step::Remove {
                first: 1,
                second: 2,
            },
        ]
    );
}

#[test]
fn pre_existing_gap_at_root_still_allows_earlier_pair_before_closing() {
    let piles = build_piles(
        &[
            (0, Rank::Eight),
            (2, Rank::Two),
            (3, Rank::Three),
            (4, Rank::Four),
            (5, Rank::Eight),
            (7, Rank::Two),
            (8, Rank::Three),
            (9, Rank::Four),
        ],
        &[],
    );
    let truth = search_reference(ReferenceTable::from_piles(&piles), 5_000)
        .0
        .unwrap()
        .is_ok();
    assert!(truth);
    let pos = Position::from_piles(&piles).unwrap();
    assert!(matches!(
        run_best_first_table(&pos, 5_000, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
    assert!(matches!(
        run(Strategy::DepthFirst, &pos, 5_000, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
}

#[test]
fn two_by_two_identical_rank_block_with_earlier_pair_matches_reference() {
    let piles = build_piles(
        &[
            (0, Rank::Seven),
            (1, Rank::Seven),
            (2, Rank::Nine),
            (3, Rank::Nine),
            (5, Rank::Seven),
            (6, Rank::Seven),
        ],
        &[],
    );
    let pos = Position::from_piles(&piles).unwrap();
    assert!(matches!(
        run_best_first_table(&pos, 5_000, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
    assert!(matches!(
        run(Strategy::DepthFirst, &pos, 5_000, NO_HOOKS).outcome,
        Outcome::Won(_)
    ));
}

fn reachable_positions(root: &Position, pruned: bool, mode: u8) -> (HashSet<u128>, usize) {
    let mut seen = HashSet::from([root.key()]);
    let mut edges = 0usize;
    let mut steps = StepBuf::new();
    if mode == 0 {
        let mut queue = VecDeque::from([root.clone()]);
        while let Some(pos) = queue.pop_front() {
            if pruned {
                pos.steps(&mut steps);
            } else {
                pos.direct(&mut steps);
            }
            for step in steps.iter() {
                edges += 1;
                let mut child = pos.clone();
                child.apply(step);
                if seen.insert(child.key()) {
                    queue.push_back(child);
                }
            }
        }
    } else {
        let mut stack = vec![root.clone()];
        while let Some(pos) = stack.pop() {
            if pruned {
                pos.steps(&mut steps);
            } else {
                pos.direct(&mut steps);
            }
            let list: Vec<Step> = if mode == 2 {
                steps.to_vec().into_iter().rev().collect()
            } else {
                steps.to_vec()
            };
            for step in list {
                edges += 1;
                let mut child = pos.clone();
                child.apply(step);
                if seen.insert(child.key()) {
                    stack.push(child);
                }
            }
        }
    }
    (seen, edges)
}

#[test]
fn pruned_search_reaches_exact_same_positions_as_full_search() {
    let mut full_edges = 0usize;
    let mut pruned_edges = 0usize;
    let mut total_states = 0usize;
    for seed in 0..120u64 {
        let mut rng = SplitMix64::new(seed.wrapping_add(1000));
        let rank_count = 2 + usize::try_from(rng.below(3)).unwrap();
        let pair_count = 3 + usize::try_from(rng.below(3)).unwrap();
        let mut deck = Vec::with_capacity(pair_count * 2);
        for _ in 0..pair_count {
            let rank = Rank::ALL[usize::try_from(rng.below(rank_count as u64)).unwrap()];
            deck.push(rank);
            deck.push(rank);
        }
        for i in (1..deck.len()).rev() {
            let j = usize::try_from(rng.below((i + 1) as u64)).unwrap();
            deck.swap(i, j);
        }
        let grid_cards = deck.len().min(4 + usize::try_from(rng.below(7)).unwrap());
        let has_gaps = seed % 2 == 1;
        let mut grid = Vec::with_capacity(grid_cards);
        let mut slot = 0usize;
        for &rank in &deck[..grid_cards] {
            if has_gaps && slot < GRID_SIZE - (grid_cards - grid.len()) && rng.below(3) == 0 {
                slot += 1;
            }
            grid.push((slot, rank));
            slot += 1;
        }
        let piles = build_piles(&grid, &deck[grid_cards..]);
        let root = Position::from_piles(&piles).unwrap();
        let (full, f_edges) = reachable_positions(&root, false, 0);
        full_edges += f_edges;
        total_states += full.len();
        for mode in 0..=2u8 {
            let (pruned, p_edges) = reachable_positions(&root, true, mode);
            assert_eq!(
                pruned, full,
                "reachable set mismatch on seed {seed}, mode {mode}"
            );
            if mode == 0 {
                pruned_edges += p_edges;
            }
        }
    }
    assert!(total_states > 1_000, "too few states: {total_states}");
    assert!(
        pruned_edges < full_edges,
        "pruning did not reduce edges: {pruned_edges} vs {full_edges}"
    );
}

#[test]
fn small_constructed_boards_with_rank_collisions_match_reference() {
    let mut won = 0u32;
    let mut lost = 0u32;
    for seed in 0..CONSTRUCTED_BOARDS {
        let mut rng = SplitMix64::new(seed.wrapping_add(1));
        let rank_count = 3 + usize::try_from(rng.below(4)).unwrap();
        let pair_count = 3 + usize::try_from(rng.below(4)).unwrap();
        let mut deck = Vec::with_capacity(pair_count * 2);
        for _ in 0..pair_count {
            let rank = Rank::ALL[usize::try_from(rng.below(rank_count as u64)).unwrap()];
            deck.push(rank);
            deck.push(rank);
        }
        for i in (1..deck.len()).rev() {
            let j = usize::try_from(rng.below((i + 1) as u64)).unwrap();
            deck.swap(i, j);
        }
        let grid_cards = deck.len().min(4 + usize::try_from(rng.below(7)).unwrap());
        let has_gaps = seed % 2 == 1;
        let mut grid = Vec::with_capacity(grid_cards);
        let mut slot = 0usize;
        for &rank in &deck[..grid_cards] {
            if has_gaps && slot < GRID_SIZE - (grid_cards - grid.len()) && rng.below(3) == 0 {
                slot += 1;
            }
            grid.push((slot, rank));
            slot += 1;
        }
        let piles = build_piles(&grid, &deck[grid_cards..]);
        let Some(ref_result) = search_reference(ReferenceTable::from_piles(&piles), 50_000).0
        else {
            continue;
        };
        let truth = ref_result.is_ok();
        let pos = Position::from_piles(&piles).unwrap();
        let bfs = run_best_first_table(&pos, COMPARE_BUDGET, NO_HOOKS);
        let dfs = run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS);
        assert_eq!(
            matches!(bfs.outcome, Outcome::Won(_)),
            truth,
            "BFS disagreed on constructed seed {seed}"
        );
        assert_eq!(
            matches!(bfs.outcome, Outcome::Exhausted(_)),
            !truth,
            "BFS did not prove constructed seed {seed}"
        );
        assert_eq!(
            matches!(dfs.outcome, Outcome::Won(_)),
            truth,
            "DFS disagreed on constructed seed {seed}"
        );
        assert_eq!(
            matches!(dfs.outcome, Outcome::Exhausted(_)),
            !truth,
            "DFS did not prove constructed seed {seed}"
        );
        if truth {
            won += 1;
        } else {
            lost += 1;
        }
    }
    assert!(won >= 100 && lost >= 50, "won={won}, lost={lost}");
}

#[test]
fn step_codes_round_trip_and_reject_invalid() {
    assert_eq!(Position::pack_step(Step::Close), Some(0));
    assert_eq!(Position::unpack_step(0), Some(Step::Close));
    for &(first, second) in &ADJACENT_PAIRS {
        let step = Step::Remove { first, second };
        let raw = Position::pack_step(step).unwrap();
        assert_eq!(Position::unpack_step(raw), Some(step));
    }
    let invalid = [
        Step::Remove {
            first: 0,
            second: 0,
        },
        Step::Remove {
            first: 1,
            second: 0,
        },
        Step::Remove {
            first: 4,
            second: 5,
        },
        Step::Remove {
            first: 0,
            second: 24,
        },
        Step::Remove {
            first: 25,
            second: 26,
        },
    ];
    for step in invalid {
        assert_eq!(Position::pack_step(step), None, "{step:?}");
    }
    let mut accepted = 0usize;
    for raw in 0..=u16::MAX {
        if let Some(step) = Position::unpack_step(raw) {
            assert_eq!(Position::pack_step(step), Some(raw), "raw {raw}");
            accepted += 1;
        }
    }
    assert_eq!(accepted, ADJACENT_PAIR_COUNT + 1);
}

#[test]
fn layout_codec_round_trips_and_matches_whole_best_first() {
    assert_eq!(size_of::<[u64; 2]>(), 16);
    assert_eq!(size_of::<u128>(), 16);
    let contract = CodecContract {
        codec_of: Layout::of,
        same: Position::same_exact,
    };
    contract.check_random_games(CLASSIC, |game| Position::from_piles(&game.piles()).unwrap());
    let root = Position::from_piles(&deal(CLASSIC, 0).piles()).unwrap();
    contract.check_walk(
        &root,
        42,
        Picks {
            steps: 60,
            choices: 4,
        },
        |_, _| {},
    );
    contract.assert_same_best_first(&root, 10_000, "seed 0");
    let unwinnable = Position::from_piles(&deal(CLASSIC, 2).piles()).unwrap();
    contract.assert_same_best_first(&unwinnable, 10_000, "seed 2");
    let faults = Faults {
        damage: |code: &[u64; 2]| [code[0] | (1u64 << 63), code[1]],
        restores: &[0, 1, 5],
        keeps: &[0, 1, 5],
    };
    contract.check_faults(&root, &faults, |codec| {
        run_stored(&root, |_| Some(codec), 10_000, NO_HOOKS)
    });
}

#[test]
fn mid_game_positions_with_gaps_agree_with_reference() {
    walk(CLASSIC, |game, seed, history| {
        if history.len() % 5 != 0 || game.is_won() {
            return;
        }
        let piles = game.piles();
        let Some(ref_result) = search_reference(ReferenceTable::from_piles(&piles), 5_000).0 else {
            return;
        };
        let truth = ref_result.is_ok();
        let position = Position::from_piles(&piles).unwrap();
        let searched = run_best_first_table(&position, COMPARE_BUDGET, NO_HOOKS);
        match searched.outcome {
            Outcome::Won(moves) => {
                assert!(truth, "seed {seed} step {}: false win", history.len());
                let ended = advanced(game, &moves);
                assert!(ended.is_won());
            }
            Outcome::Exhausted(_) => {
                assert!(
                    !truth,
                    "seed {seed} step {}: false unwinnable",
                    history.len()
                );
            }
            Outcome::OutOfBudget | Outcome::Stopped => {
                panic!("seed {seed} step {} did not decide", history.len());
            }
        }
    });
}

#[test]
fn all_200_pinned_seeds_match_reference_on_best_first() {
    for (seed, &expected) in CLASSIC_VERDICTS.iter().enumerate() {
        let seed = u64::try_from(seed).unwrap();
        let game = deal(CLASSIC, seed);
        let position = Position::from_piles(&game.piles()).unwrap();
        let searched = run_best_first_table(&position, COMPARE_BUDGET, NO_HOOKS);
        match searched.outcome {
            Outcome::Won(moves) => {
                assert!(expected, "seed {seed}: false winnable");
                let mut replay = deal(CLASSIC, seed);
                for mv in moves {
                    replay.apply(mv).unwrap();
                }
                assert!(replay.is_won(), "seed {seed}: moves did not win");
            }
            Outcome::Exhausted(_) => {
                assert!(!expected, "seed {seed}: false unwinnable");
            }
            Outcome::OutOfBudget | Outcome::Stopped => {
                panic!("seed {seed}: unknown at budget {COMPARE_BUDGET}");
            }
        }
    }
}

#[test]
#[ignore = "compare BestFirst and DepthFirst node counts on seeds 0..200"]
fn measure_seeds_0_to_199() {
    let budget = 200_000;
    for (label, use_bfs) in [("BestFirst", true), ("DepthFirst", false)] {
        let mut won = 0usize;
        let mut lost = 0usize;
        let mut unknown = 0usize;
        let mut total_nodes = 0u64;
        let mut max_nodes = 0u64;
        let mut worst_seed = 0u64;
        let mut node_list = Vec::with_capacity(200);
        for (seed, &expected) in CLASSIC_VERDICTS.iter().enumerate() {
            let seed = u64::try_from(seed).unwrap();
            let game = deal(CLASSIC, seed);
            let position = Position::from_piles(&game.piles()).unwrap();
            let searched = if use_bfs {
                run_best_first_table(&position, budget, NO_HOOKS)
            } else {
                run(Strategy::DepthFirst, &position, budget, NO_HOOKS)
            };
            total_nodes += searched.nodes;
            node_list.push(searched.nodes);
            if searched.nodes > max_nodes {
                max_nodes = searched.nodes;
                worst_seed = seed;
            }
            match searched.outcome {
                Outcome::Won(moves) => {
                    assert!(expected, "{label} seed {seed}: false winnable");
                    let mut replay = deal(CLASSIC, seed);
                    for mv in moves {
                        replay.apply(mv).unwrap();
                    }
                    assert!(replay.is_won());
                    won += 1;
                }
                Outcome::Exhausted(_) => {
                    assert!(!expected, "{label} seed {seed}: false unwinnable");
                    lost += 1;
                }
                Outcome::OutOfBudget | Outcome::Stopped => {
                    unknown += 1;
                }
            }
        }
        node_list.sort_unstable();
        let p50 = node_list[100];
        let p90 = node_list[180];
        let p99 = node_list[198];
        println!(
            "{label}: won={won}, lost={lost}, unknown={unknown}, total_nodes={total_nodes}, avg={}, p50={p50}, p90={p90}, p99={p99}, max={max_nodes} (seed {worst_seed})",
            total_nodes / 200
        );
    }
}
