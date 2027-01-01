//! Unit, contract, and 200-seed reference-comparison tests for the Monte Carlo solver model
//! (Classic, with parameterized helpers shared by Thirteens).

use super::grid::{ADJACENT_PAIR_COUNT, ADJACENT_PAIRS, GRID_SIZE};
use super::layout::Layout;
use super::position::Position;
use super::reference_tests::{
    CLASSIC, CLASSIC_RULES, CLASSIC_VERDICTS, ReferenceTable, RuleSet, search_reference,
};
use super::steps::Step;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{Game, GameOptions, MonteCarloRules, Variant, deal, deal_with};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::rng::SplitMix64;
use crate::solver_models::search::{
    Model, Outcome, StepBuf, Strategy, VisitedKey, run, run_best_first_table, run_stored,
};
use crate::solver_models::tests::{
    CodecContract, Faults, NO_HOOKS, Picks, Tally, advanced, same_moves, walk_with,
};

pub(super) const COMPARE_BUDGET: u64 = 100_000;

pub(super) fn make_card(id: u16, rank: Rank) -> TableCard {
    TableCard {
        card: Card {
            id: CardId(id),
            suit: Suit::Clubs,
            rank,
        },
        face_up: true,
    }
}

pub(super) fn build_piles(grid: &[(usize, Rank)], stock: &[Rank]) -> Vec<PileSnapshot> {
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

pub(super) fn shuffle_and_deal_small(
    deck: &mut [Rank],
    min_grid: usize,
    has_gaps: bool,
    rng: &mut SplitMix64,
) -> Vec<PileSnapshot> {
    for i in (1..deck.len()).rev() {
        let j = usize::try_from(rng.below((i + 1) as u64)).unwrap();
        deck.swap(i, j);
    }
    let grid_cards = deck
        .len()
        .min(min_grid + usize::try_from(rng.below(7)).unwrap());
    let mut grid = Vec::with_capacity(grid_cards);
    let mut slot = 0usize;
    for &rank in &deck[..grid_cards] {
        if has_gaps && slot < GRID_SIZE - (grid_cards - grid.len()) && rng.below(3) == 0 {
            slot += 1;
        }
        grid.push((slot, rank));
        slot += 1;
    }
    build_piles(&grid, &deck[grid_cards..])
}

pub(super) fn place_full_grid_with_gaps(deck: &[Rank], rng: &mut SplitMix64) -> Vec<PileSnapshot> {
    let gaps = usize::try_from(rng.below(3)).unwrap();
    let grid_cards = GRID_SIZE - gaps;
    let mut grid = Vec::with_capacity(grid_cards);
    let mut empty = [false; GRID_SIZE];
    let mut placed_gaps = 0usize;
    while placed_gaps < gaps {
        let slot = usize::try_from(rng.below(GRID_SIZE as u64)).unwrap();
        if !empty[slot] {
            empty[slot] = true;
            placed_gaps += 1;
        }
    }
    let mut next_card = 0usize;
    for (slot, &is_empty) in empty.iter().enumerate() {
        if !is_empty {
            grid.push((slot, deck[next_card]));
            next_card += 1;
        }
    }
    build_piles(&grid, &deck[grid_cards..])
}

/// Builds a small constructed Classic deal whose rank multiplicities stay within a standard deck
/// (at most 4 cards of each rank) so the adjacency-closure dead test exercises every board.
pub(super) fn constructed_board(
    seed: u64,
    rank_min: usize,
    rank_span: u64,
    pair_min: usize,
) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed.wrapping_add(1));
    let rank_count = rank_min + usize::try_from(rng.below(rank_span)).unwrap();
    let max_pairs = rank_count * 2;
    let pair_count = (pair_min + usize::try_from(rng.below(4)).unwrap()).min(max_pairs);
    let mut used = [0u8; 13];
    let mut deck = Vec::with_capacity(pair_count * 2);
    while deck.len() < pair_count * 2 {
        let r = usize::try_from(rng.below(rank_count as u64)).unwrap();
        if used[r] < 4 {
            used[r] += 2;
            deck.push(Rank::ALL[r]);
            deck.push(Rank::ALL[r]);
        }
    }
    shuffle_and_deal_small(&mut deck, 4, seed % 2 == 1, &mut rng)
}

pub(super) fn check_direct_and_replay(set: RuleSet) {
    walk_with(set.variant(), set.options(), |game, seed, history| {
        let position = set.position(&game.piles());
        let mut direct = StepBuf::new();
        position.direct(&mut direct);
        let model = direct
            .iter()
            .map(|step| position.engine_move(step))
            .collect();
        same_moves(
            model,
            game.legal_moves(),
            &format!("{set:?} seed {seed} after {} moves", history.len()),
        );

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
            assert_eq!(
                hot.key(),
                cold.key(),
                "{set:?} seed {seed} after {}",
                history.len()
            );
            assert!(hot.same_exact(&cold));
            let next = advanced(game, &moves);
            assert_eq!(cold.is_won(), next.is_won());
            let from_engine = set.position(&next.piles());
            assert!(cold.same_state(&from_engine));
            let mut after_direct = StepBuf::new();
            cold.direct(&mut after_direct);
            let mut engine_direct = StepBuf::new();
            from_engine.direct(&mut engine_direct);
            assert_eq!(after_direct.to_vec(), engine_direct.to_vec());
            check_order_of_removals(set, moves[0], &cold, next.as_ref());
        }
    });
}

/// After `played` the search leaves out only the removals that begin before its place: they do not
/// hinder each other, so that order is searched the other way round. Gaps that close by themselves
/// allow no such order.
fn check_order_of_removals(set: RuleSet, played: Move, position: &Position, game: &dyn Game) {
    let first_place = |mv: Move| match mv {
        Move::Remove {
            first: PileRef::Tableau(place),
            ..
        } => Some(place),
        _ => None,
    };
    let done = first_place(played).filter(|_| !set.auto_close);
    let comes_before = |mv: Move| first_place(mv).is_some_and(|first| Some(first) < done);
    let mut steps = StepBuf::new();
    position.steps(&mut steps);
    let searched = steps.iter().map(|step| position.engine_move(step));
    let legal = game.legal_moves().into_iter();
    let expected = legal.filter(|&mv| !comes_before(mv));
    let context = format_args!("{set:?} after {played:?}");
    same_moves(searched.collect(), expected.collect(), &context);
}

pub(super) fn check_mid_game_positions_for<M, B>(
    variant: Variant,
    options: GameOptions,
    stride: usize,
    read_model: impl Fn(&[PileSnapshot]) -> M,
    read_ref: impl Fn(&[PileSnapshot]) -> B,
    least: Tally,
    label: &str,
) where
    M: Model,
    B: super::reference_tests::RefBoard,
{
    let mut tally = Tally::default();
    walk_with(variant, options, |game, seed, history| {
        if history.len() % stride != 0 || game.is_won() {
            return;
        }
        let piles = game.piles();
        let Some(ref_result) = search_reference(read_ref(&piles), 5_000).0 else {
            return;
        };
        let truth = ref_result.is_ok();
        let position = read_model(&piles);
        let searched = run(Strategy::DepthFirst, &position, COMPARE_BUDGET, NO_HOOKS);
        let ctx = format!("{label} seed {seed} step {}", history.len());
        tally.judge_model(&ctx, truth, &position, &searched.outcome);
        if let Outcome::Won(moves) = searched.outcome {
            assert!(advanced(game, &moves).is_won(), "{ctx}");
        }
    });
    tally.assert_at_least(least, label);
}

pub(super) fn check_mid_game_positions(set: RuleSet, stride: usize, least: Tally) {
    check_mid_game_positions_for(
        set.variant(),
        set.options(),
        stride,
        |piles| set.position(piles),
        |piles| set.table(piles),
        least,
        &format!("{set:?} mid-game positions"),
    );
}

pub(super) struct PinnedSpec<'a> {
    pub(super) variant: Variant,
    pub(super) options: GameOptions,
    pub(super) dfs_total: u64,
    pub(super) dfs_max: u64,
    pub(super) require_root_dead: bool,
    pub(super) label: &'a str,
}

pub(super) fn check_all_200_pinned_seeds_for<M>(
    spec: PinnedSpec,
    verdicts: &[bool; 200],
    read_model: impl Fn(&[PileSnapshot]) -> M,
) where
    M: Model,
    M::Key: VisitedKey,
{
    let mut root_dead = 0u32;
    let mut dfs_total_nodes = 0u64;
    let mut dfs_max_nodes = 0u64;
    for (seed, &expected) in verdicts.iter().enumerate() {
        let seed = u64::try_from(seed).unwrap();
        let game = deal_with(spec.variant, seed, spec.options);
        let position = read_model(&game.piles());
        assert!(
            !(position.is_dead() && expected),
            "{} seed {seed}: false dead",
            spec.label
        );
        root_dead += u32::from(position.is_dead());
        let dfs = run(Strategy::DepthFirst, &position, COMPARE_BUDGET, NO_HOOKS);
        dfs_total_nodes += dfs.nodes;
        dfs_max_nodes = dfs_max_nodes.max(dfs.nodes);
        let bfs = run_best_first_table(&position, COMPARE_BUDGET, NO_HOOKS);
        for (name, searched) in [("DFS", dfs), ("BFS", bfs)] {
            match searched.outcome {
                Outcome::Won(moves) => {
                    assert!(
                        expected,
                        "{} {name} seed {seed}: false winnable",
                        spec.label
                    );
                    let mut replay = deal_with(spec.variant, seed, spec.options);
                    for mv in moves {
                        replay.apply(mv).unwrap();
                    }
                    assert!(
                        replay.is_won(),
                        "{} {name} seed {seed}: moves did not win",
                        spec.label
                    );
                }
                Outcome::Exhausted(_) => {
                    assert!(
                        !expected,
                        "{} {name} seed {seed}: false unwinnable",
                        spec.label
                    );
                }
                Outcome::OutOfBudget | Outcome::Stopped => {
                    panic!(
                        "{} {name} seed {seed}: unknown at budget {COMPARE_BUDGET}",
                        spec.label
                    );
                }
            }
        }
    }
    if spec.require_root_dead {
        assert!(root_dead > 0, "expected dead test to catch dead roots");
    }
    assert_eq!(dfs_total_nodes, spec.dfs_total);
    assert_eq!(dfs_max_nodes, spec.dfs_max);
}

pub(super) fn check_all_200_pinned_seeds(
    set: RuleSet,
    verdicts: &[bool; 200],
    dfs_total: u64,
    dfs_max: u64,
    require_root_dead: bool,
) {
    check_all_200_pinned_seeds_for(
        PinnedSpec {
            variant: set.variant(),
            options: set.options(),
            dfs_total,
            dfs_max,
            require_root_dead,
            label: &format!("{set:?}"),
        },
        verdicts,
        |piles| set.position(piles),
    );
}

#[test]
fn direct_steps_and_apply_replay_match_engine_on_random_games() {
    check_direct_and_replay(CLASSIC_RULES);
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
    let mut pos = Position::from_piles(MonteCarloRules::Classic, &piles).unwrap();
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
    let overlap_pos = Position::from_piles(MonteCarloRules::Classic, &overlap).unwrap();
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
    let pos = Position::from_piles(MonteCarloRules::Classic, &piles).unwrap();
    assert!(!pos.is_dead());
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
    let pos = Position::from_piles(MonteCarloRules::Classic, &piles).unwrap();
    assert!(!pos.is_dead());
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
fn step_codes_round_trip_and_reject_invalid() {
    assert_eq!(Position::pack_step(Step::Close), Some(0));
    assert_eq!(Position::unpack_step(0), Some(Step::Close));
    for &(first, second) in &ADJACENT_PAIRS {
        let step = Step::Remove { first, second };
        let raw = Position::pack_step(step).unwrap();
        assert_eq!(Position::unpack_step(raw), Some(step));
    }
    for slot in 0..u8::try_from(GRID_SIZE).unwrap() {
        let step = Step::RemoveLone { slot };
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
        Step::RemoveLone { slot: 25 },
        Step::RemoveLone { slot: u8::MAX },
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
    assert_eq!(accepted, ADJACENT_PAIR_COUNT + GRID_SIZE + 1);
}

#[test]
fn layout_codec_round_trips_and_matches_whole_best_first() {
    assert_eq!(size_of::<[u64; 2]>(), 16);
    assert_eq!(size_of::<u128>(), 16);
    let contract = CodecContract {
        codec_of: Layout::of,
        same: Position::same_exact,
    };
    contract.check_random_games(CLASSIC, |game| {
        Position::from_piles(MonteCarloRules::Classic, &game.piles()).unwrap()
    });
    let root = Position::from_piles(MonteCarloRules::Classic, &deal(CLASSIC, 0).piles()).unwrap();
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
    let unwinnable =
        Position::from_piles(MonteCarloRules::Classic, &deal(CLASSIC, 2).piles()).unwrap();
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
    check_mid_game_positions(
        CLASSIC_RULES,
        5,
        Tally {
            won: 10,
            lost: 10,
            dead: 5,
        },
    );
}

#[test]
fn all_200_pinned_seeds_match_reference_on_depth_first_and_best_first() {
    check_all_200_pinned_seeds(CLASSIC_RULES, &CLASSIC_VERDICTS, 35_463, 10_300, true);
}
