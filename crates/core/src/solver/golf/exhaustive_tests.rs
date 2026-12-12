//! Exhaustive checks of the Golf dead test and solver against unpruned searches: on real late-game
//! engine positions (`Game::legal_moves`, full pile keys) and on small constructed tables.

use super::Position;
use crate::card::{CardId, Rank, Suit};
use crate::game::{Game, Variant, deal};
use crate::games::golf::{COLUMN_CARDS, COLUMNS};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver::search::{Outcome, Strategy, run};
use crate::solver::tests::{NO_FINISH, pile};
use crate::solver::{SolveBudget, Verdict, solve};
use std::collections::HashSet;

const ENGINE_PER_VERDICT: usize = 30;
const CONSTRUCTED_POSITIONS: u64 = 400;
const LEAST_CONSTRUCTED_PER_VERDICT: usize = 50;
const MAX_ENGINE_NODES: usize = 4_000;
const MODEL_BUDGET: u64 = 100_000;
const QUICK_SOLVE_BUDGET: u64 = 5_000;

type EngineKey = Vec<(PileRef, Vec<CardId>)>;

fn engine_key(game: &dyn Game) -> EngineKey {
    game.piles()
        .into_iter()
        .map(|p| (p.pile, p.cards.into_iter().map(|c| c.card.id).collect()))
        .collect()
}

fn replay(seed: u64, prefix: &[Move], tail: &[Move]) -> Box<dyn Game> {
    let mut game = deal(Variant::Golf, seed);
    for &mv in prefix.iter().chain(tail) {
        game.apply(mv).unwrap();
    }
    game
}

/// Completely unpruned exhaustive DFS on the real Golf engine from `(seed, prefix)`.
fn engine_can_win(seed: u64, prefix: &[Move]) -> Option<bool> {
    let start = replay(seed, prefix, &[]);
    if start.is_won() {
        return Some(true);
    }
    let mut seen = HashSet::from([engine_key(start.as_ref())]);
    let mut stack: Vec<Vec<Move>> = vec![Vec::new()];
    while let Some(path) = stack.pop() {
        let game = replay(seed, prefix, &path);
        for mv in game.legal_moves() {
            let mut next_path = path.clone();
            next_path.push(mv);
            let next_game = replay(seed, prefix, &next_path);
            if next_game.is_won() {
                return Some(true);
            }
            if !seen.insert(engine_key(next_game.as_ref())) {
                continue;
            }
            if seen.len() > MAX_ENGINE_NODES {
                return None;
            }
            stack.push(next_path);
        }
    }
    Some(false)
}

fn model_can_win(position: &Position) -> bool {
    match run(Strategy::DepthFirst, position, MODEL_BUDGET, NO_FINISH).outcome {
        Outcome::Won(_) => true,
        Outcome::Exhausted(_) => false,
        Outcome::OutOfBudget | Outcome::Stopped => panic!("small position exceeded model budget"),
    }
}

fn remaining_counts(piles: &[PileSnapshot]) -> (usize, usize) {
    let mut tableau = 0;
    let mut stock = 0;
    for snapshot in piles {
        match snapshot.pile {
            PileRef::Tableau(_) => tableau += snapshot.cards.len(),
            PileRef::Stock => stock += snapshot.cards.len(),
            _ => {}
        }
    }
    (tableau, stock)
}

fn random_late_prefix(seed: u64) -> Option<Vec<Move>> {
    let mut game = deal(Variant::Golf, seed);
    let mut history = Vec::new();
    let mut rng = SplitMix64::new(seed.wrapping_add(1));
    loop {
        let (tableau, stock) = remaining_counts(&game.piles());
        if !game.is_won() && tableau > 0 && tableau <= 9 && stock <= 3 {
            return Some(history);
        }
        let moves = game.legal_moves();
        if moves.is_empty() {
            return None;
        }
        let bound = u64::try_from(moves.len()).unwrap();
        let mv = moves[usize::try_from(rng.below(bound)).unwrap()];
        game.apply(mv).unwrap();
        history.push(mv);
    }
}

fn winnable_late_prefix(seed: u64) -> Option<Vec<Move>> {
    let Verdict::Winnable { moves } =
        solve(Variant::Golf, seed, SolveBudget::nodes(QUICK_SOLVE_BUDGET))
    else {
        return None;
    };
    let tail_len = 5 + usize::try_from(seed % 5).unwrap();
    let cut = moves.len().checked_sub(tail_len)?;
    Some(moves[..cut].to_vec())
}

fn check_engine_position(seed: u64, prefix: &[Move]) -> Option<(bool, bool)> {
    let expected = engine_can_win(seed, prefix)?;
    let game = replay(seed, prefix, &[]);
    let position = Position::from_piles(&game.piles()).unwrap();
    let dead = position.is_dead();
    if dead {
        assert!(!expected, "seed {seed}: dead test rejected a winnable deal");
    }
    assert_eq!(model_can_win(&position), expected, "seed {seed}");
    Some((expected, dead))
}

#[test]
fn dead_test_and_solver_agree_with_exhaustive_engine_on_late_positions() {
    let mut winnable = 0;
    let mut unwinnable = 0;
    let mut dead_hits = 0;
    let mut seed = 0u64;
    while winnable < ENGINE_PER_VERDICT || unwinnable < ENGINE_PER_VERDICT {
        seed += 1;
        if winnable < ENGINE_PER_VERDICT
            && let Some(prefix) = winnable_late_prefix(seed)
            && let Some((won, _)) = check_engine_position(seed, &prefix)
            && won
        {
            winnable += 1;
        }
        if unwinnable < ENGINE_PER_VERDICT
            && let Some(prefix) = random_late_prefix(seed)
            && let Some((won, dead)) = check_engine_position(seed, &prefix)
            && !won
        {
            unwinnable += 1;
            dead_hits += usize::from(dead);
        }
    }
    assert!(dead_hits >= 10, "dead_hits={dead_hits}");
}

fn unpruned_can_win(start: &Position) -> bool {
    if start.is_won() {
        return true;
    }
    let mut seen = HashSet::from([start.key()]);
    let mut stack = vec![start.clone()];
    let mut steps = crate::solver::search::StepBuf::new();
    let mut sink = Vec::new();
    while let Some(state) = stack.pop() {
        steps.clear();
        state.direct(&mut steps);
        for step in steps.iter() {
            let mut next = state.clone();
            sink.clear();
            next.play_step(step, &mut sink);
            if next.is_won() {
                return true;
            }
            if seen.insert(next.key()) {
                stack.push(next);
            }
        }
    }
    false
}

const RANK_CODES: [&str; 13] = [
    "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
];
const SUIT_CODES: [char; 4] = ['C', 'D', 'H', 'S'];

fn card_code(suit: Suit, rank: Rank) -> String {
    let suit_idx = match suit {
        Suit::Clubs => 0,
        Suit::Diamonds => 1,
        Suit::Hearts => 2,
        Suit::Spades => 3,
    };
    format!(
        "{}{}",
        RANK_CODES[usize::from(rank.index())],
        SUIT_CODES[suit_idx]
    )
}

fn constructed_position(seed: u64) -> Position {
    let mut rng = SplitMix64::new(seed);
    let mut below = |n: usize| usize::try_from(rng.below(u64::try_from(n).unwrap())).unwrap();
    let compact = seed.is_multiple_of(2);
    let rank_window = if compact {
        4 + below(3)
    } else {
        Rank::ALL.len()
    };
    let rank_start = below(Rank::ALL.len() + 1 - rank_window);
    let mut deck: Vec<String> = Suit::ALL
        .into_iter()
        .flat_map(|s| {
            Rank::ALL[rank_start..rank_start + rank_window]
                .iter()
                .map(move |&r| card_code(s, r))
        })
        .collect();
    for i in (1..deck.len()).rev() {
        deck.swap(i, below(i + 1));
    }
    let mut cursor = 0;
    let mut take = |n: usize| {
        let slice = deck[cursor..cursor + n].join(" ");
        cursor += n;
        slice
    };
    let tableau_cards = 2 + below(6);
    let stock_cards = below(4);
    let waste_cards = usize::from(below(12) != 0);
    let mut columns: [Vec<String>; COLUMNS] = std::array::from_fn(|_| Vec::new());
    for _ in 0..tableau_cards {
        let col = below(COLUMNS);
        if columns[col].len() < COLUMN_CARDS {
            columns[col].push(take(1));
        }
    }
    let stock = take(stock_cards);
    let waste = take(waste_cards);
    let mut piles = vec![
        pile(PileRef::Stock, &stock, ""),
        pile(PileRef::Waste, "", &waste),
    ];
    for (index, cards) in columns.iter().enumerate() {
        let text = cards.join(" ");
        piles.push(pile(
            PileRef::Tableau(u8::try_from(index).unwrap()),
            "",
            &text,
        ));
    }
    Position::from_piles(&piles).unwrap()
}

#[test]
fn dead_test_and_solver_agree_with_unpruned_search_on_constructed_positions() {
    let mut winnable = 0;
    let mut unwinnable = 0;
    let mut dead_hits = 0;
    for seed in 0..CONSTRUCTED_POSITIONS {
        let position = constructed_position(seed);
        let expected = unpruned_can_win(&position);
        if position.is_dead() {
            assert!(
                !expected,
                "constructed seed {seed}: dead test rejected a winnable position"
            );
            dead_hits += 1;
        }
        assert_eq!(
            model_can_win(&position),
            expected,
            "constructed seed {seed}"
        );
        if expected {
            winnable += 1;
        } else {
            unwinnable += 1;
        }
    }
    assert!(
        winnable >= LEAST_CONSTRUCTED_PER_VERDICT,
        "winnable={winnable}"
    );
    assert!(
        unwinnable >= LEAST_CONSTRUCTED_PER_VERDICT,
        "unwinnable={unwinnable}"
    );
    assert!(dead_hits >= 25, "dead_hits={dead_hits}");
}
