//! The verdicts of the model checked against the naive search of `naive.rs`.

use super::Position;
use super::naive::Naive;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{DrawCount, Variant, deal};
use crate::games::snapshot;
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver::face::{Face, RANKS, fits_alternating, rank, suit};
use crate::solver::search::{Outcome, Strategy, run};
use crate::solver::tests::{no_finish, pile, walk};
use std::collections::HashSet;

const RANDOM_POSITIONS: u64 = 1_000;
/// The most cards off the foundations in a random position, which keeps the naive search small.
const MOST_HIGH_CARDS_OUT: u8 = 2;
const LEAST_OF_EACH_VERDICT: u32 = 50;
const MODEL_BUDGET: u64 = 1_000_000;

fn model_can_win(draw: DrawCount, piles: &[PileSnapshot]) -> bool {
    let position = Position::from_piles(draw, piles).unwrap();
    match run(Strategy::DepthFirst, &position, MODEL_BUDGET, &no_finish).outcome {
        Outcome::Won(_) => true,
        Outcome::Exhausted => false,
        Outcome::OutOfBudget => panic!("the position is too large"),
    }
}

fn draw_size(draw: DrawCount) -> usize {
    match draw {
        DrawCount::One => 1,
        DrawCount::Three => 3,
    }
}

fn naive_can_win(draw: DrawCount, piles: &[PileSnapshot]) -> bool {
    Naive::from_piles(piles).can_win(draw_size(draw))
}

#[test]
fn the_naive_rules_are_the_engine_rules() {
    for draw in [DrawCount::One, DrawCount::Three] {
        walk(Variant::Klondike(draw), |game, seed, history| {
            let naive: HashSet<Naive> = Naive::from_piles(&game.piles())
                .successors(draw_size(draw))
                .into_iter()
                .collect();
            let engine: HashSet<Naive> = game
                .legal_moves()
                .into_iter()
                .map(|mv| {
                    let mut next = deal(Variant::Klondike(draw), seed);
                    for &played in history.iter().chain(std::iter::once::<&Move>(&mv)) {
                        next.apply(played).unwrap();
                    }
                    Naive::from_piles(&next.piles())
                })
                .collect();
            assert!(naive == engine, "{draw:?} seed {seed}");
        });
    }
}

fn cards(faces: &[Face]) -> Vec<Card> {
    let card = |&face: &Face| Card {
        id: CardId(u16::from(face)),
        suit: Suit::ALL[usize::from(suit(face))],
        rank: Rank::ALL[usize::from(rank(face))],
    };
    faces.iter().map(card).collect()
}

fn foundations(heights: [u8; 4]) -> Vec<PileSnapshot> {
    (0..4_u8)
        .zip(heights)
        .map(|(s, height)| {
            let home: Vec<Face> = (0..height).map(|r| s * RANKS + r).collect();
            snapshot(PileRef::Foundation(s), &[], &cards(&home))
        })
        .collect()
}

/// The length of the longest alternating run that ends the column.
fn run_length(column: &[Face]) -> usize {
    let fitting = |pair: &&[Face]| fits_alternating(pair[0], pair[1]);
    1 + column.windows(2).rev().take_while(fitting).count()
}

/// A table with a few cards of uneven foundations left out, shuffled into two columns and the talon.
fn random_position(seed: u64) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed);
    let mut below =
        |bound: usize| usize::try_from(rng.below(u64::try_from(bound).unwrap())).unwrap();
    let mut heights = [RANKS - MOST_HIGH_CARDS_OUT; 4];
    heights[below(4)] -= u8::try_from(1 + below(3)).unwrap();
    let mut out: Vec<Face> = (0..4_u8)
        .flat_map(|s| (heights[usize::from(s)]..RANKS).map(move |r| s * RANKS + r))
        .collect();
    for i in (1..out.len()).rev() {
        out.swap(i, below(i + 1));
    }
    let (mut stock, mut waste, mut columns) = (vec![], vec![], [vec![], vec![]]);
    let share = 3 + below(10);
    for card in out {
        match below(share) {
            0 => stock.push(card),
            1 => waste.push(card),
            at => columns[at % 2].push(card),
        }
    }
    let mut piles = foundations(heights);
    piles.push(snapshot(PileRef::Stock, &cards(&stock), &[]));
    piles.push(snapshot(PileRef::Waste, &[], &cards(&waste)));
    for (i, column) in (0..).zip(columns).filter(|(_, column)| !column.is_empty()) {
        let up = 1 + below(run_length(&column));
        let (down, up) = column.split_at(column.len() - up);
        piles.push(snapshot(PileRef::Tableau(i), &cards(down), &cards(up)));
    }
    piles
}

#[test]
fn the_model_agrees_with_the_naive_search_on_random_small_positions() {
    let mut verdicts = [0_u32; 2];
    for draw in [DrawCount::One, DrawCount::Three] {
        for seed in 0..RANDOM_POSITIONS {
            let piles = random_position(seed);
            let expected = naive_can_win(draw, &piles);
            assert_eq!(model_can_win(draw, &piles), expected, "{draw:?} {seed}");
            verdicts[usize::from(expected)] += 1;
        }
    }
    assert!(
        verdicts.iter().all(|&count| count >= LEAST_OF_EACH_VERDICT),
        "{verdicts:?}"
    );
}

/// The queen of spades is on top and both red jacks are home, but the ten of clubs can only leave
/// the last face-down cards over a red jack taken back from its foundation onto that queen.
#[test]
fn a_card_a_returning_foundation_card_needs_as_a_base_stays_out() {
    let mut piles = foundations([8, 11, 11, 11]);
    let buried = "QC KH KD QH QD KS KC 9C";
    piles.push(pile(PileRef::Tableau(0), buried, "10C"));
    piles.push(pile(PileRef::Tableau(1), "JC", "QS"));
    for draw in [DrawCount::One, DrawCount::Three] {
        assert!(naive_can_win(draw, &piles), "{draw:?}");
        assert!(model_can_win(draw, &piles), "{draw:?}");
    }
}
