//! A second, naive search of the Klondike rules that forces no move and prunes none, so that a
//! mistake in the model cannot hide in both.

use super::position::DECK;
use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::solver::face::{self, Face, KING, RANKS, fits_alternating, rank, suit};
use std::collections::{BinaryHeap, HashSet};

const NAIVE_LIMIT: usize = 1_000_000;

#[derive(Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Column {
    down: Vec<Face>,
    up: Vec<Face>,
}

impl Column {
    fn takes(&self, card: Face) -> bool {
        match self.up.last() {
            Some(&top) => fits_alternating(top, card),
            None => rank(card) == KING,
        }
    }

    /// Removes the cards from `start` up and turns over the card they uncover.
    fn cut(&mut self, start: usize) -> Vec<Face> {
        let run = self.up.split_off(start);
        if self.up.is_empty() {
            self.up.extend(self.down.pop());
        }
        run
    }
}

/// The columns are sorted: the rules treat them alike.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct Naive {
    columns: [Column; 7],
    stock: Vec<Face>,
    waste: Vec<Face>,
    found: [u8; 4],
}

fn faces<'a>(cards: impl Iterator<Item = &'a TableCard>) -> Vec<Face> {
    cards.map(|card| face::face(card.card)).collect()
}

impl Naive {
    pub(super) fn from_piles(piles: &[PileSnapshot]) -> Self {
        let mut found = [0; 4];
        for i in 0..4 {
            let cards = face::cards_of(piles, PileRef::Foundation(i));
            if let Some(last) = cards.last() {
                found[usize::from(suit(face::face(last.card)))] =
                    u8::try_from(cards.len()).unwrap();
            }
        }
        let mut naive = Self {
            columns: std::array::from_fn(|i| {
                let cards = face::cards_of(piles, PileRef::Tableau(u8::try_from(i).unwrap()));
                Column {
                    down: faces(cards.iter().filter(|card| !card.face_up)),
                    up: faces(cards.iter().filter(|card| card.face_up)),
                }
            }),
            stock: faces(face::cards_of(piles, PileRef::Stock).iter()),
            waste: faces(face::cards_of(piles, PileRef::Waste).iter()),
            found,
        };
        naive.columns.sort();
        naive
    }

    pub(super) fn successors(&self, draw: usize) -> Vec<Self> {
        let mut out = Vec::new();
        self.turn_stock(draw, &mut out);
        if let Some(&card) = self.waste.last() {
            let mut rest = self.clone();
            rest.waste.pop();
            rest.place_home(card, &mut out);
            rest.place_on_columns(&[card], None, &mut out);
        }
        for from in 0..self.columns.len() {
            let up = &self.columns[from].up;
            for start in 0..up.len() {
                let mut rest = self.clone();
                let run = rest.columns[from].cut(start);
                if let [card] = run[..] {
                    rest.place_home(card, &mut out);
                }
                rest.place_on_columns(&run, Some(from), &mut out);
            }
        }
        for s in (0..4_u8).filter(|&s| self.found[usize::from(s)] > 0) {
            let mut rest = self.clone();
            rest.found[usize::from(s)] -= 1;
            let card = s * RANKS + rest.found[usize::from(s)];
            rest.place_on_columns(&[card], None, &mut out);
        }
        out
    }

    fn turn_stock(&self, draw: usize, out: &mut Vec<Self>) {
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

    fn place_home(&self, card: Face, out: &mut Vec<Self>) {
        if self.found[usize::from(suit(card))] == rank(card) {
            let mut next = self.clone();
            next.found[usize::from(suit(card))] += 1;
            next.columns.sort();
            out.push(next);
        }
    }

    fn place_on_columns(&self, run: &[Face], from: Option<usize>, out: &mut Vec<Self>) {
        for to in (0..self.columns.len()).filter(|&to| Some(to) != from) {
            if self.columns[to].takes(run[0]) {
                let mut next = self.clone();
                next.columns[to].up.extend(run);
                next.columns.sort();
                out.push(next);
            }
        }
    }

    fn home_count(&self) -> u8 {
        self.found.iter().sum()
    }

    /// Takes the position with the most cards home first, which only finds a win sooner.
    pub(super) fn can_win(self, draw: usize) -> bool {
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
