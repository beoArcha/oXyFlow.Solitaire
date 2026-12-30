//! Unit, contract, 200-seed reference-comparison, and 1,000-seed tests for the Nestor solver
//! model.

use super::super::reference_tests::search_reference;
use super::super::tests::{
    PinnedSpec, check_all_200_pinned_seeds_for, check_mid_game_positions_for, make_card,
};
use super::layout::Layout;
use super::position::{COLUMN_HEIGHT, COLUMNS, FREE_CARDS, HEIGHT_BITS, PLACES, Position};
use super::reference_tests::{NESTOR, NESTOR_VERDICTS, NestorTable, deal_nestor, options};
use super::steps::Step;
use crate::card::Rank;
use crate::game::{Game, GameOptions, deal};
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver_models::search::{
    Model, Outcome, StateCodec, StepBuf, Strategy, run, run_stored,
};
use crate::solver_models::tests::{
    CodecContract, Faults, NO_HOOKS, Picks, Tally, advanced, same_moves, walk_with,
};

pub(super) const COMPARE_BUDGET: u64 = 50_000;

pub(super) fn build_nestor_piles(columns: &[&[Rank]], free: &[Option<Rank>]) -> Vec<PileSnapshot> {
    let mut id = 0u16;
    let mut piles = vec![PileSnapshot {
        pile: PileRef::Foundation(0),
        cards: Vec::new(),
    }];
    for col in 0..COLUMNS {
        let ranks = columns.get(col).copied().unwrap_or(&[]);
        let cards = ranks
            .iter()
            .map(|&rank| {
                let tc = make_card(id, rank);
                id += 1;
                tc
            })
            .collect();
        piles.push(PileSnapshot {
            pile: PileRef::Tableau(u8::try_from(col).unwrap()),
            cards,
        });
    }
    for slot in 0..FREE_CARDS {
        let card = free.get(slot).copied().flatten().map(|rank| {
            let tc = make_card(id, rank);
            id += 1;
            tc
        });
        piles.push(PileSnapshot {
            pile: PileRef::Cell(u8::try_from(slot).unwrap()),
            cards: card.into_iter().collect(),
        });
    }
    piles
}

/// Builds a small constructed Nestor board with `pair_count` rank pairs distributed across
/// columns (height `<= 6`) and up to 4 open reserve slots.
pub(super) fn constructed_nestor_board(
    seed: u64,
    rank_min: usize,
    rank_span: u64,
    pair_min: usize,
) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed.wrapping_add(12_345));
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
    for i in (1..deck.len()).rev() {
        let j = usize::try_from(rng.below((i + 1) as u64)).unwrap();
        deck.swap(i, j);
    }
    let free_count = deck.len().min(usize::try_from(rng.below(5)).unwrap());
    let mut free = [None; FREE_CARDS];
    for (slot, &rank) in deck[..free_count].iter().enumerate() {
        free[slot] = Some(rank);
    }
    let mut cols: [Vec<Rank>; COLUMNS] = std::array::from_fn(|_| Vec::new());
    let active_cols = 3 + usize::try_from(rng.below(4)).unwrap();
    for &rank in &deck[free_count..] {
        let mut c = usize::try_from(rng.below(active_cols as u64)).unwrap();
        while cols[c].len() >= COLUMN_HEIGHT {
            c = (c + 1) % COLUMNS;
        }
        cols[c].push(rank);
    }
    let col_slices: Vec<&[Rank]> = cols.iter().map(Vec::as_slice).collect();
    build_nestor_piles(&col_slices, &free)
}

/// Along random games: the steps of the model are the moves of the engine, both ways of playing a
/// step lead where the engine does, and a key read back is the position it came from.
fn check_steps_replay_and_keys(reserve_row: bool) {
    let read = |game: &dyn Game| Position::from_piles_with(reserve_row, &game.piles()).unwrap();
    walk_with(NESTOR, options(reserve_row), |game, seed, history| {
        let context = format!("row {reserve_row} seed {seed} after {}", history.len());
        let layout = Layout::of(&read(deal_nestor(reserve_row, seed).as_ref())).unwrap();
        let position = read(game);
        let decoded = layout.decode(&position.key()).unwrap();
        assert!(decoded.same_state(&position), "{context}");
        let mut steps = StepBuf::new();
        position.direct(&mut steps);
        let moves = steps.iter().map(|step| position.engine_move(step));
        same_moves(moves.collect(), game.legal_moves(), &context);
        position.steps(&mut steps);
        for step in steps.iter() {
            let code = Position::pack_step(step).unwrap();
            assert_eq!(Position::unpack_step(code), Some(step));
            let mut hot = position.clone();
            hot.apply(step);
            let mut cold = position.clone();
            let mut moves = Vec::new();
            cold.replay(step, &mut moves);
            assert_eq!(hot.key(), cold.key(), "{context}");
            assert!(hot.same_exact(&cold));
            let next = advanced(game, &moves);
            assert_eq!(cold.is_won(), next.is_won());
            let from_engine = read(next.as_ref());
            assert!(cold.same_state(&from_engine));
            assert!(layout.decode(&cold.key()).unwrap().same_state(&from_engine));
        }
    });
}

#[test]
fn steps_replay_and_keys_match_engine_on_random_games() {
    check_steps_replay_and_keys(false);
    check_steps_replay_and_keys(true);
}

#[test]
fn step_codes_round_trip_and_reject_invalid() {
    for first in 0..PLACES as u8 {
        for second in (first + 1)..PLACES as u8 {
            let step = Step { first, second };
            let raw = Position::pack_step(step).unwrap();
            assert_eq!(Position::unpack_step(raw), Some(step));
        }
    }
    let invalid = [
        Step {
            first: 0,
            second: 0,
        },
        Step {
            first: 2,
            second: 1,
        },
        Step {
            first: 0,
            second: 12,
        },
        Step {
            first: 12,
            second: 13,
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
    assert_eq!(accepted, PLACES * (PLACES - 1) / 2);
}

#[test]
fn layout_codec_round_trips_and_matches_whole_best_first() {
    assert_eq!(size_of::<u32>(), 4);
    let contract = CodecContract {
        codec_of: Layout::of,
        same: Position::same_exact,
    };
    contract.check_random_games(NESTOR, |game| Position::from_piles(&game.piles()).unwrap());
    let root = Position::from_piles(&deal(NESTOR, 1).piles()).unwrap();
    contract.check_walk(
        &root,
        42,
        Picks {
            steps: 40,
            choices: 4,
        },
        |_, _| {},
    );
    contract.assert_same_best_first(&root, 10_000, "Nestor seed 1");
    let unwinnable = Position::from_piles(&deal(NESTOR, 0).piles()).unwrap();
    contract.assert_same_best_first(&unwinnable, 10_000, "Nestor seed 0");
    let faults = Faults {
        damage: |code: &u32| *code | (1u32 << 31),
        restores: &[0, 1, 5],
        keeps: &[0, 1, 5],
    };
    contract.check_faults(&root, &faults, |codec| {
        run_stored(&root, |_| Some(codec), 10_000, NO_HOOKS)
    });
}

#[test]
fn layout_decode_rejects_column_height_above_root() {
    let piles = build_nestor_piles(&[&[Rank::Ace, Rank::Two]], &[Some(Rank::Ace)]);
    let root = Position::from_piles(&piles).unwrap();
    let layout = Layout::of(&root).unwrap();
    let col0_shift = (COLUMNS as u32 - 1) * HEIGHT_BITS + FREE_CARDS as u32;
    let taller_col0 = root.key() + (1u32 << col0_shift);
    assert!(layout.decode(&taller_col0).is_none());
}

#[test]
fn layout_decode_rejects_reserve_bit_absent_from_root() {
    let piles = build_nestor_piles(&[&[Rank::Ace]], &[Some(Rank::Ace), None, None, None]);
    let root = Position::from_piles(&piles).unwrap();
    let layout = Layout::of(&root).unwrap();
    let extra_reserve = root.key() | (1u32 << 1);
    assert!(layout.decode(&extra_reserve).is_none());
}

#[test]
fn mid_game_positions_agree_with_reference() {
    for reserve_row in [false, true] {
        check_mid_game_positions_for(
            NESTOR,
            options(reserve_row),
            4,
            |piles| Position::from_piles_with(reserve_row, piles).unwrap(),
            |piles| NestorTable::from_piles_with(reserve_row, piles),
            Tally {
                won: 10,
                lost: 10,
                dead: 5,
            },
            &format!("Nestor mid-game positions, row {reserve_row}"),
        );
    }
}

#[test]
fn pinned_full_deck_winnable_and_unwinnable_deals_match_engine_and_reference() {
    for seed in [1u64, 4, 7, 11, 555] {
        let pos = Position::from_piles(&deal(NESTOR, seed).piles()).unwrap();
        let searched = run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS);
        let Outcome::Won(moves) = searched.outcome else {
            panic!("Nestor seed {seed}: expected winnable");
        };
        let mut replay = deal(NESTOR, seed);
        for mv in moves {
            replay.apply(mv).unwrap();
        }
        assert!(replay.is_won(), "Nestor seed {seed}: replay did not win");
    }
    for seed in [0u64, 2, 19, 27, 72, 144, 337] {
        let piles = deal(NESTOR, seed).piles();
        assert!(
            search_reference(NestorTable::from_piles(&piles), 20_000)
                .0
                .unwrap()
                .is_err(),
            "Nestor seed {seed}: reference expected unwinnable"
        );
        let pos = Position::from_piles(&piles).unwrap();
        assert!(
            matches!(
                run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS).outcome,
                Outcome::Exhausted(_)
            ),
            "Nestor seed {seed}: solver expected unwinnable"
        );
    }
}

#[test]
fn all_200_pinned_seeds_match_reference_on_depth_first_and_best_first() {
    check_all_200_pinned_seeds_for(
        PinnedSpec {
            variant: NESTOR,
            options: GameOptions::DEFAULT,
            dfs_total: 11_057,
            dfs_max: 413,
            require_root_dead: false,
            label: "Nestor",
        },
        &NESTOR_VERDICTS,
        |piles| Position::from_piles(piles).unwrap(),
    );
}

#[test]
fn seeds_0_to_999_have_no_unknown_and_every_win_replays_on_engine() {
    let mut won = 0usize;
    let mut lost = 0usize;
    let mut total_nodes = 0u64;
    let mut max_won = 0u64;
    let mut max_lost = 0u64;
    for seed in 0..1_000u64 {
        let pos = Position::from_piles(&deal(NESTOR, seed).piles()).unwrap();
        let searched = run(Strategy::DepthFirst, &pos, COMPARE_BUDGET, NO_HOOKS);
        total_nodes += searched.nodes;
        match searched.outcome {
            Outcome::Won(moves) => {
                let mut replay = deal(NESTOR, seed);
                for mv in moves {
                    replay.apply(mv).unwrap();
                }
                assert!(replay.is_won(), "Nestor seed {seed}: replay did not win");
                won += 1;
                max_won = max_won.max(searched.nodes);
            }
            Outcome::Exhausted(_) => {
                lost += 1;
                max_lost = max_lost.max(searched.nodes);
            }
            Outcome::OutOfBudget | Outcome::Stopped => {
                panic!("Nestor seed {seed}: unknown at budget {COMPARE_BUDGET}");
            }
        }
    }
    assert_eq!((won, lost), (696, 304));
    assert_eq!(total_nodes, 56_273);
    assert_eq!(max_won, 663);
    assert_eq!(max_lost, 596);
}
