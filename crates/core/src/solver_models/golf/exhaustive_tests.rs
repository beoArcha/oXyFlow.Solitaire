//! The Golf dead test and solver judged by the oracle of `tests/oracle.rs`: on real late-game engine
//! positions and on small constructed tables.

use super::Position;
use crate::card::{Rank, Suit};
use crate::game::{GameOptions, Variant, deal, deal_with};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver::{SolveBudget, Verdict, solve};
use crate::solver_models::search::{Outcome, Strategy, run};
use crate::solver_models::tests::{
    NO_HOOKS, Table, Tally, advanced, can_win, check_table_rules, pile,
};
use crate::table_shape::golf::{COLUMN_CARDS, COLUMNS};

const ENGINE_PER_VERDICT: u32 = 30;
const LEAST_LATE: Tally = Tally {
    won: 0,
    lost: ENGINE_PER_VERDICT,
    dead: 10,
};
const CONSTRUCTED_POSITIONS: u64 = 400;
const LEAST_CONSTRUCTED: Tally = Tally {
    won: 50,
    lost: 50,
    dead: 25,
};
const MAX_ENGINE_NODES: usize = 4_000;
const MODEL_BUDGET: u64 = 100_000;
const QUICK_SOLVE_BUDGET: u64 = 5_000;

fn searched(position: &Position) -> Outcome {
    run(Strategy::DepthFirst, position, MODEL_BUDGET, NO_HOOKS).outcome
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

/// Judges the position after `prefix` and returns whether it can be won. `None` when the exhaustive
/// search would be too large.
fn judge_engine_position(seed: u64, prefix: &[Move], tally: &mut Tally) -> Option<bool> {
    let start_game = deal_with(Variant::Golf, seed, GameOptions::DEFAULT);
    let game = advanced(start_game.as_ref(), prefix);
    let position = Position::from_piles(&game.piles()).unwrap();
    let truth = can_win(game, MAX_ENGINE_NODES)?;
    let context = format!("seed {seed} after {} moves", prefix.len());
    tally.judge_model(&context, truth, &position, &searched(&position));
    Some(truth)
}

#[test]
fn dead_test_and_solver_agree_with_exhaustive_engine_on_late_positions() {
    let (mut near_wins, mut random) = (Tally::default(), Tally::default());
    let mut seed = 0u64;
    while near_wins.won < ENGINE_PER_VERDICT || random.lost < ENGINE_PER_VERDICT {
        seed += 1;
        if near_wins.won < ENGINE_PER_VERDICT
            && let Some(prefix) = winnable_late_prefix(seed)
        {
            judge_engine_position(seed, &prefix, &mut near_wins);
        }
        if random.lost < ENGINE_PER_VERDICT
            && let Some(prefix) = random_late_prefix(seed)
        {
            judge_engine_position(seed, &prefix, &mut random);
        }
    }
    random.assert_at_least(LEAST_LATE, "late positions");
}

/// The ranks of a constructed table, the top card of every pile last.
#[derive(Clone, PartialEq, Eq, Hash)]
struct GolfTable {
    columns: Vec<Vec<u8>>,
    stock: Vec<u8>,
    waste: Option<u8>,
}

impl GolfTable {
    fn from_piles(piles: &[PileSnapshot]) -> Self {
        let mut table = Self {
            columns: Vec::new(),
            stock: Vec::new(),
            waste: None,
        };
        for snapshot in piles {
            let mut ranks = snapshot.cards.iter().map(|card| card.card.rank.index());
            match snapshot.pile {
                PileRef::Tableau(_) => table.columns.push(ranks.collect()),
                PileRef::Stock => table.stock = ranks.collect(),
                _ => table.waste = ranks.next_back(),
            }
        }
        table
    }
}

impl Table for GolfTable {
    type Key = Self;

    fn is_won(&self) -> bool {
        self.columns.iter().all(Vec::is_empty)
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let mut out = Vec::new();
        let mut turned = self.clone();
        if let Some(card) = turned.stock.pop() {
            turned.waste = Some(card);
            out.push(turned);
        }
        for column in 0..self.columns.len() {
            let mut played = self.clone();
            let card = played.columns[column].pop();
            if let (Some(card), Some(waste)) = (card, self.waste)
                && card.abs_diff(waste) == 1
            {
                played.waste = Some(card);
                out.push(played);
            }
        }
        out.into_iter()
    }

    fn key_and_cards_left(&self) -> (Self, usize) {
        (self.clone(), self.columns.iter().map(Vec::len).sum())
    }
}

#[test]
fn the_constructed_tables_have_the_engine_rules() {
    check_table_rules(Variant::Golf, GolfTable::from_piles);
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

fn constructed_table(seed: u64) -> Vec<PileSnapshot> {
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
    piles
}

#[test]
fn dead_test_and_solver_agree_with_unpruned_search_on_constructed_positions() {
    let mut tally = Tally::default();
    for seed in 0..CONSTRUCTED_POSITIONS {
        let piles = constructed_table(seed);
        let position = Position::from_piles(&piles).unwrap();
        let truth = can_win(GolfTable::from_piles(&piles), usize::MAX).unwrap();
        let context = format!("constructed seed {seed}");
        tally.judge_model(&context, truth, &position, &searched(&position));
    }
    tally.assert_at_least(LEAST_CONSTRUCTED, "constructed positions");
}
