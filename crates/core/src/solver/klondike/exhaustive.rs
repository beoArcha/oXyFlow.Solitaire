//! The verdicts of the model checked against a second, naive search of the Klondike rules that
//! forces no move, prunes none and keys a position by its exact card order, so that a mistake in the
//! pruning or in the canonical key cannot hide in both.

use super::Position;
use super::position::DECK;
use crate::game::{DrawCount, Variant, deal};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::rng::SplitMix64;
use crate::solver::face::{self, Face, KING, RANKS, fits_alternating, is_red, rank, suit};
use crate::solver::search::{Outcome, Strategy, run};
use crate::solver::tests::{no_finish, pile, run_of, walk};
use std::collections::{BinaryHeap, HashSet};

const SUIT_LETTERS: [char; 4] = ['C', 'D', 'H', 'S'];
const RANDOM_POSITIONS: u64 = 300;
/// The most cards off the foundations in a random position, which keeps the naive search small.
const MOST_HIGH_CARDS_OUT: usize = 2;
const NAIVE_LIMIT: usize = 3_000_000;
const MODEL_BUDGET: u64 = 3_000_000;

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Naive {
    down: [Vec<Face>; 7],
    up: [Vec<Face>; 7],
    stock: Vec<Face>,
    waste: Vec<Face>,
    found: [u8; 4],
}

fn faces<'a>(cards: impl Iterator<Item = &'a TableCard>) -> Vec<Face> {
    cards.map(|card| face::face(card.card)).collect()
}

impl Naive {
    fn from_piles(piles: &[PileSnapshot]) -> Self {
        let column = |i: usize| face::cards_of(piles, PileRef::Tableau(u8::try_from(i).unwrap()));
        let mut found = [0; 4];
        for i in 0..4 {
            let cards = face::cards_of(piles, PileRef::Foundation(i));
            if let Some(last) = cards.last() {
                found[usize::from(suit(face::face(last.card)))] =
                    u8::try_from(cards.len()).unwrap();
            }
        }
        Self {
            down: std::array::from_fn(|i| faces(column(i).iter().filter(|c| !c.face_up))),
            up: std::array::from_fn(|i| faces(column(i).iter().filter(|c| c.face_up))),
            stock: faces(face::cards_of(piles, PileRef::Stock).iter()),
            waste: faces(face::cards_of(piles, PileRef::Waste).iter()),
            found,
        }
    }

    fn takes(&self, column: usize, card: Face) -> bool {
        match self.up[column].last() {
            Some(&top) => fits_alternating(top, card),
            None => rank(card) == KING,
        }
    }

    fn goes_home(&self, card: Face) -> bool {
        self.found[usize::from(suit(card))] == rank(card)
    }

    fn turn_over(&mut self, column: usize) {
        if self.up[column].is_empty() {
            self.up[column].extend(self.down[column].pop());
        }
    }

    fn successors(&self, draw: usize) -> Vec<Self> {
        let mut out = Vec::new();
        self.stock_move(draw, &mut out);
        if let Some(&card) = self.waste.last() {
            if self.goes_home(card) {
                let mut next = self.clone();
                next.waste.pop();
                next.found[usize::from(suit(card))] += 1;
                out.push(next);
            }
            for to in (0..7).filter(|&to| self.takes(to, card)) {
                let mut next = self.clone();
                next.waste.pop();
                next.up[to].push(card);
                out.push(next);
            }
        }
        self.column_successors(&mut out);
        self.foundation_successors(&mut out);
        out
    }

    fn stock_move(&self, draw: usize, out: &mut Vec<Self>) {
        let mut next = self.clone();
        if next.stock.is_empty() {
            if next.waste.is_empty() {
                return;
            }
            next.stock = std::mem::take(&mut next.waste);
            next.stock.reverse();
        } else {
            for _ in 0..draw {
                next.waste.extend(next.stock.pop());
            }
        }
        out.push(next);
    }

    fn column_successors(&self, out: &mut Vec<Self>) {
        for from in 0..7 {
            if let Some(&card) = self.up[from].last()
                && self.goes_home(card)
            {
                let mut next = self.clone();
                next.up[from].pop();
                next.found[usize::from(suit(card))] += 1;
                next.turn_over(from);
                out.push(next);
            }
            for start in 0..self.up[from].len() {
                let card = self.up[from][start];
                for to in (0..7).filter(|&to| to != from && self.takes(to, card)) {
                    let mut next = self.clone();
                    let run = next.up[from].split_off(start);
                    next.up[to].extend(run);
                    next.turn_over(from);
                    out.push(next);
                }
            }
        }
    }

    fn foundation_successors(&self, out: &mut Vec<Self>) {
        for s in 0..4_u8 {
            let height = self.found[usize::from(s)];
            if height == 0 {
                continue;
            }
            let card = s * RANKS + height - 1;
            for to in (0..7).filter(|&to| self.takes(to, card)) {
                let mut next = self.clone();
                next.found[usize::from(s)] -= 1;
                next.up[to].push(card);
                out.push(next);
            }
        }
    }

    fn home_count(&self) -> u8 {
        self.found.iter().sum()
    }

    /// Takes the position with the most cards home first, which only finds a win sooner.
    fn can_win(self, draw: usize) -> bool {
        let mut seen = HashSet::from([self.clone()]);
        let mut open = BinaryHeap::from([(self.home_count(), self)]);
        while let Some((home, position)) = open.pop() {
            if home == DECK {
                return true;
            }
            for next in position.successors(draw) {
                if seen.insert(next.clone()) {
                    open.push((next.home_count(), next));
                }
            }
            assert!(seen.len() < NAIVE_LIMIT, "the position is too large");
        }
        false
    }
}

fn model_can_win(draw: DrawCount, piles: &[PileSnapshot]) -> bool {
    let position = Position::from_piles(draw, piles).unwrap();
    match run(Strategy::BestFirst, &position, MODEL_BUDGET, &no_finish).outcome {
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
            let naive = Naive::from_piles(&game.piles()).successors(draw_size(draw));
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
            let naive: HashSet<Naive> = naive.into_iter().collect();
            assert!(naive == engine, "{draw:?} seed {seed}");
        });
    }
}

/// The first `height` cards of the suit as text, ace first.
fn home(letter: char, height: usize) -> String {
    run_of(letter, 1)
        .split(' ')
        .take(height)
        .collect::<Vec<_>>()
        .join(" ")
}

fn foundations(heights: [usize; 4]) -> Vec<PileSnapshot> {
    (0..4)
        .map(|s| {
            let cards = home(SUIT_LETTERS[s], heights[s]);
            pile(PileRef::Foundation(u8::try_from(s).unwrap()), "", &cards)
        })
        .collect()
}

fn text(card: Face) -> String {
    run_of(SUIT_LETTERS[usize::from(suit(card))], 1)
        .split(' ')
        .nth(usize::from(rank(card)))
        .unwrap()
        .to_string()
}

fn texts(cards: &[Face]) -> String {
    cards
        .iter()
        .map(|&card| text(card))
        .collect::<Vec<_>>()
        .join(" ")
}

fn below(rng: &mut SplitMix64, bound: usize) -> usize {
    usize::try_from(rng.below(u64::try_from(bound).unwrap())).unwrap()
}

/// The length of the longest alternating run that ends the column.
fn run_length(cards: &[Face]) -> usize {
    1 + cards
        .windows(2)
        .rev()
        .take_while(|pair| {
            rank(pair[0]) == rank(pair[1]) + 1 && is_red(pair[0]) != is_red(pair[1])
        })
        .count()
}

/// A table with a few cards of uneven foundations left out, shuffled into the columns and the talon.
fn random_position(seed: u64) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed);
    let mut out = [MOST_HIGH_CARDS_OUT; 4];
    out[below(&mut rng, 4)] = 3 + below(&mut rng, 3);
    let heights = out.map(|count| 13 - count);
    let mut cards: Vec<Face> = (0..4_u8)
        .flat_map(|s| {
            let from = u8::try_from(heights[usize::from(s)]).unwrap();
            (from..RANKS).map(move |r| s * RANKS + r)
        })
        .collect();
    for i in (1..cards.len()).rev() {
        cards.swap(i, below(&mut rng, i + 1));
    }
    let mut columns: [Vec<Face>; 2] = Default::default();
    let (mut stock, mut waste) = (Vec::new(), Vec::new());
    let share = 3 + below(&mut rng, 10);
    for card in cards {
        match below(&mut rng, share) {
            0 => stock.push(card),
            1 => waste.push(card),
            at => columns[at % 2].push(card),
        }
    }
    let mut piles = foundations(heights);
    piles.push(pile(PileRef::Stock, &texts(&stock), ""));
    piles.push(pile(PileRef::Waste, "", &texts(&waste)));
    for (i, column) in columns.iter().enumerate().filter(|(_, c)| !c.is_empty()) {
        let up = 1 + below(&mut rng, run_length(column));
        let (down, up) = column.split_at(column.len() - up);
        let at = PileRef::Tableau(u8::try_from(i).unwrap());
        piles.push(pile(at, &texts(down), &texts(up)));
    }
    piles
}

#[test]
fn the_model_agrees_with_the_naive_search_on_random_small_positions() {
    let mut verdicts = [0_u32; 2];
    for draw in [DrawCount::One, DrawCount::Three] {
        for seed in 0..std::env::var("N").ok().and_then(|n| n.parse().ok()).unwrap_or(RANDOM_POSITIONS) {
            let piles = random_position(seed);
            let expected = naive_can_win(draw, &piles);
            assert_eq!(model_can_win(draw, &piles), expected, "{draw:?} {seed}");
            verdicts[usize::from(expected)] += 1;
        }
    }
    println!("VERDICTS {verdicts:?}");
    assert!(verdicts.iter().all(|&count| count > 20), "{verdicts:?}");
}

/// The queen of spades is on top and both red jacks are home, but the ten of clubs can only leave
/// the last face-down cards over a red jack taken back from its foundation onto that queen.
fn a_queen_that_must_stay() -> Vec<PileSnapshot> {
    let mut piles = foundations([8, 11, 11, 11]);
    piles.push(pile(
        PileRef::Tableau(0),
        "QC KH KD QH QD KS KC 9C",
        "10C",
    ));
    piles.push(pile(PileRef::Tableau(1), "JC", "QS"));
    piles
}

#[test]
fn a_card_a_foundation_card_may_still_need_as_a_base_stays_out() {
    for draw in [DrawCount::One, DrawCount::Three] {
        let piles = a_queen_that_must_stay();
        assert!(naive_can_win(draw, &piles), "{draw:?}");
        assert!(model_can_win(draw, &piles), "{draw:?}");
    }
}
