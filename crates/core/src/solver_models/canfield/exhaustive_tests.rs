//! The verdicts of the model judged by the oracle of `tests/oracle.rs`, with rules of its own that
//! force no move, count no rank from the base and are compared with the engine first.

use super::Position;
use super::tests::RULES;
use crate::card::Card;
use crate::game::{GameOptions, SINGLE_DECK_SIZE, Variant};
use crate::games::snapshot;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::rules::{descending_alternating_wrap, fits_alternating_wrap, next_rank_up_wrap};
use crate::solver_models::face::{Face, RANKS, cards_of};
use crate::solver_models::search::{Strategy, run};
use crate::solver_models::tests::{NO_HOOKS, Table, Tally, advanced, can_win, cards, walk_with};
use std::collections::HashSet;

const COLUMNS: usize = 4;
const SMALL_POSITIONS: u64 = 400;
/// Positions that a draw of three wins only when a waste card that looks safe stays where it is.
const UNSAFE_WASTE_POSITIONS: [u64; 2] = [4_644, 4_806];
/// Positions the exhaustive search may keep before it gives a position up.
const LIMIT: usize = 20_000;
const MODEL_BUDGET: u64 = 100_000;
const LEAST: Tally = Tally {
    won: 100,
    lost: 20,
    dead: 0,
};

/// Canfield as its rules text has it. The columns are sorted: the rules treat them alike.
#[derive(Clone)]
struct Naive {
    draw: usize,
    partial_move: bool,
    base: u8,
    found: [Vec<Card>; 4],
    columns: [Vec<Card>; COLUMNS],
    reserve: Vec<Card>,
    stock: Vec<Card>,
    waste: Vec<Card>,
}

fn suit_of(card: Card) -> usize {
    usize::from(crate::rules::suit_index(card.suit))
}

impl Naive {
    fn from_piles(piles: &[PileSnapshot], options: GameOptions) -> Self {
        let cards = |pile| -> Vec<Card> { cards_of(piles, pile).iter().map(|c| c.card).collect() };
        let mut found: [Vec<Card>; 4] = Default::default();
        for home in (0..4).map(|at| cards(PileRef::Foundation(at))) {
            if let Some(&first) = home.first() {
                found[suit_of(first)] = home;
            }
        }
        let base = found.iter().find_map(|home| home.first()).unwrap();
        let mut naive = Self {
            draw: if options.canfield_draw_one { 1 } else { 3 },
            partial_move: options.canfield_partial_move,
            base: base.rank.index(),
            columns: [0, 1, 2, 3].map(|at| cards(PileRef::Tableau(at))),
            reserve: cards(PileRef::Cell(0)),
            stock: cards(PileRef::Stock),
            waste: cards(PileRef::Waste),
            found,
        };
        naive.columns.sort_by_key(|column| ids(column));
        naive
    }

    fn turn_stock(&self) -> Option<Self> {
        let mut next = self.clone();
        if next.stock.is_empty() {
            next.stock = next.waste.drain(..).rev().collect();
            return (!next.stock.is_empty()).then_some(next);
        }
        for _ in 0..next.draw {
            next.waste.extend(next.stock.pop());
        }
        Some(next)
    }

    fn goes_home(&self, card: Card) -> bool {
        let home = &self.found[suit_of(card)];
        match home.last() {
            None => card.rank.index() == self.base,
            Some(top) => {
                home.len() < usize::from(RANKS)
                    && next_rank_up_wrap(top.rank.index()) == card.rank.index()
            }
        }
    }

    /// `self` lacks `run`, which came from the column `from` or, when it is `None`, from another
    /// pile.
    fn place(&self, run: &[Card], from: Option<usize>, out: &mut Vec<Self>) {
        if let [card] = run
            && self.goes_home(*card)
        {
            let mut next = self.clone();
            next.found[suit_of(*card)].push(*card);
            out.push(next.refilled(from));
        }
        let whole = from.is_none_or(|from| self.columns[from].is_empty());
        if !(whole || self.partial_move) {
            return;
        }
        assert!(descending_alternating_wrap(run));
        for to in (0..COLUMNS).filter(|&to| Some(to) != from) {
            let top = self.columns[to].last();
            if top.is_none_or(|&top| fits_alternating_wrap(top, run[0])) {
                let mut next = self.clone();
                next.columns[to].extend(run);
                out.push(next.refilled(from));
            }
        }
    }

    fn refilled(mut self, from: Option<usize>) -> Self {
        if let Some(from) = from
            && self.columns[from].is_empty()
        {
            self.columns[from].extend(self.reserve.pop());
        }
        self.columns.sort_by_key(|column| ids(column));
        self
    }
}

fn ids(cards: &[Card]) -> Vec<Face> {
    cards
        .iter()
        .map(|&card| crate::solver_models::face::face(card))
        .collect()
}

impl Table for Naive {
    type Key = Vec<Vec<Face>>;

    fn is_won(&self) -> bool {
        self.key_and_cards_left().1 == 0
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let mut out: Vec<Self> = self.turn_stock().into_iter().collect();
        let mut rest = self.clone();
        if let Some(card) = rest.waste.pop() {
            rest.place(&[card], None, &mut out);
        }
        let mut rest = self.clone();
        if let Some(card) = rest.reserve.pop() {
            rest.place(&[card], None, &mut out);
        }
        for from in 0..COLUMNS {
            for start in 0..self.columns[from].len() {
                let mut rest = self.clone();
                let run = rest.columns[from].split_off(start);
                rest.place(&run, Some(from), &mut out);
            }
        }
        out.into_iter()
    }

    fn key_and_cards_left(&self) -> (Self::Key, usize) {
        let piles = self.columns.iter().chain(&self.found);
        let key = piles
            .chain([&self.reserve, &self.stock, &self.waste])
            .map(|pile| ids(pile))
            .collect();
        let home: usize = self.found.iter().map(Vec::len).sum();
        (key, usize::from(SINGLE_DECK_SIZE) - home)
    }
}

#[test]
fn the_naive_rules_are_the_engine_rules_under_every_option() {
    let key = |table: Naive| table.key_and_cards_left().0;
    for options in RULES {
        walk_with(Variant::Canfield, options, |game, seed, history| {
            let read = |piles: &[PileSnapshot]| Naive::from_piles(piles, options);
            let naive: HashSet<_> = read(&game.piles()).successors().map(key).collect();
            let engine: HashSet<_> = game
                .legal_moves()
                .into_iter()
                .map(|mv| key(read(&advanced(game, &[mv]).piles())))
                .collect();
            let moves = history.len();
            assert!(naive == engine, "{options:?} seed {seed} after {moves}");
        });
    }
}

/// How many cards of each suit are home. In every fourth position one suit has at most its base
/// card and the others are nearly full; otherwise all four are about as far, which is where a card
/// that goes home too early is missed as a base.
fn random_heights(seed: u64, below: &mut impl FnMut(u8) -> u8) -> [u8; 4] {
    if seed.is_multiple_of(4) {
        let mut heights = [0; 4].map(|_| RANKS - below(4));
        heights[usize::from(below(4))] = below(2);
        return heights;
    }
    let most_out = 2 + below(4);
    [0; 4].map(|_| RANKS - most_out + below(2))
}

/// The end of a game from a random base rank: the cards that are not home are dealt as at the
/// start, first to the columns and then to the reserve and the talon.
fn small_position(seed: u64) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed);
    let mut below = |bound: u8| u8::try_from(rng.below(u64::from(bound))).unwrap();
    let heights = random_heights(seed, &mut below);
    let base = below(RANKS);
    let face = |suit: u8, height: u8| suit * RANKS + (base + height) % RANKS;
    let mut out: Vec<Face> = Vec::new();
    let mut piles = Vec::new();
    for (suit, height) in (0..).zip(heights) {
        let home: Vec<Face> = (0..height).map(|at| face(suit, at)).collect();
        piles.push(snapshot(PileRef::Foundation(suit), &[], &cards(&home)));
        out.extend((height..RANKS).map(|at| face(suit, at)));
    }
    for at in (1..out.len()).rev() {
        out.swap(at, usize::from(below(u8::try_from(at + 1).unwrap())));
    }
    for column in 0..4 {
        let card: Vec<Face> = out.pop().into_iter().collect();
        piles.push(snapshot(PileRef::Tableau(column), &[], &cards(&card)));
    }
    let most_reserved = u8::try_from(out.len()).unwrap().min(RANKS);
    let reserved = most_reserved - below(most_reserved / 2 + 1);
    let stock = out.split_off(usize::from(reserved));
    let waste_len = usize::from(below(u8::try_from(stock.len() + 1).unwrap()));
    let (waste, stock) = stock.split_at(waste_len);
    piles.push(snapshot(PileRef::Cell(0), &[], &cards(&out)));
    piles.push(snapshot(PileRef::Waste, &[], &cards(waste)));
    piles.push(snapshot(PileRef::Stock, &cards(stock), &[]));
    piles
}

fn agrees_with_the_naive_search(options: GameOptions) {
    let mut tally = Tally::default();
    for seed in (0..SMALL_POSITIONS).chain(UNSAFE_WASTE_POSITIONS) {
        let piles = small_position(seed);
        let Some(truth) = can_win(Naive::from_piles(&piles, options), LIMIT) else {
            continue;
        };
        let position = Position::from_piles(&piles, options).unwrap();
        let outcome = run(Strategy::BestFirst, &position, MODEL_BUDGET, NO_HOOKS).outcome;
        tally.judge_model(&format!("{options:?} {seed}"), truth, &position, &outcome);
    }
    tally.assert_at_least(LEAST, &format!("{options:?}"));
}

#[test]
fn the_model_agrees_with_the_naive_search_on_whole_columns_and_a_draw_of_three() {
    agrees_with_the_naive_search(RULES[0]);
}

#[test]
fn the_model_agrees_with_the_naive_search_on_parts_of_columns_and_a_draw_of_three() {
    agrees_with_the_naive_search(RULES[1]);
}

#[test]
fn the_model_agrees_with_the_naive_search_on_whole_columns_and_a_draw_of_one() {
    agrees_with_the_naive_search(RULES[2]);
}

#[test]
fn the_model_agrees_with_the_naive_search_on_parts_of_columns_and_a_draw_of_one() {
    agrees_with_the_naive_search(RULES[3]);
}
