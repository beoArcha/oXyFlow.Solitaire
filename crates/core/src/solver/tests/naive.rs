//! A second, naive search of Klondike and the Yukon family that forces no move and prunes none, so
//! that a mistake in a model cannot hide in both. Every face-up card moves with the cards above it;
//! in Klondike these always make a run.

use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::solver::face::{self, Face, KING, RANKS, rank, suit};
use std::collections::{BinaryHeap, HashSet};

const DECK: u8 = 52;

#[derive(Clone, Copy)]
pub(in crate::solver) struct NaiveRules<'a> {
    /// Whether the second card may be built onto the first.
    pub(in crate::solver) fits: &'a dyn Fn(Face, Face) -> bool,
    /// The cards one stock move turns over.
    pub(in crate::solver) draw: usize,
    pub(in crate::solver) redeals: bool,
}

#[derive(Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Column {
    down: Vec<Face>,
    up: Vec<Face>,
}

impl Column {
    fn takes(&self, card: Face, rules: NaiveRules) -> bool {
        match self.up.last() {
            Some(&top) => (rules.fits)(top, card),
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
pub(in crate::solver) struct Naive {
    columns: [Column; 7],
    stock: Vec<Face>,
    waste: Vec<Face>,
    found: [u8; 4],
}

fn faces<'a>(cards: impl Iterator<Item = &'a TableCard>) -> Vec<Face> {
    cards.map(|card| face::face(card.card)).collect()
}

impl Naive {
    pub(in crate::solver) fn from_piles(piles: &[PileSnapshot]) -> Self {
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

    pub(in crate::solver) fn successors(&self, rules: NaiveRules) -> Vec<Self> {
        let mut out = Vec::new();
        self.turn_stock(rules, &mut out);
        if let Some(&card) = self.waste.last() {
            let mut rest = self.clone();
            rest.waste.pop();
            rest.place_home(card, &mut out);
            rest.place_on_columns(&[card], None, rules, &mut out);
        }
        for from in 0..self.columns.len() {
            let up = &self.columns[from].up;
            for start in 0..up.len() {
                let mut rest = self.clone();
                let run = rest.columns[from].cut(start);
                if let [card] = run[..] {
                    rest.place_home(card, &mut out);
                }
                rest.place_on_columns(&run, Some(from), rules, &mut out);
            }
        }
        for s in (0..4_u8).filter(|&s| self.found[usize::from(s)] > 0) {
            let mut rest = self.clone();
            rest.found[usize::from(s)] -= 1;
            let card = s * RANKS + rest.found[usize::from(s)];
            rest.place_on_columns(&[card], None, rules, &mut out);
        }
        out
    }

    fn turn_stock(&self, rules: NaiveRules, out: &mut Vec<Self>) {
        let mut next = self.clone();
        if next.stock.is_empty() {
            if next.waste.is_empty() || !rules.redeals {
                return;
            }
            next.stock = std::mem::take(&mut next.waste);
            next.stock.reverse();
        } else {
            for _ in 0..rules.draw {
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

    fn place_on_columns(
        &self,
        run: &[Face],
        from: Option<usize>,
        rules: NaiveRules,
        out: &mut Vec<Self>,
    ) {
        for to in (0..self.columns.len()).filter(|&to| Some(to) != from) {
            if self.columns[to].takes(run[0], rules) {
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

    /// Takes the position with the most cards home first, which only finds a win sooner. `None` when
    /// more than `limit` positions would be needed.
    pub(in crate::solver) fn can_win(self, rules: NaiveRules, limit: usize) -> Option<bool> {
        let mut seen = HashSet::from([self.clone()]);
        let mut open = BinaryHeap::from([(self.home_count(), self)]);
        while let Some((home, position)) = open.pop() {
            if home == DECK {
                return Some(true);
            }
            for next in position.successors(rules) {
                if seen.insert(next.clone()) {
                    open.push((next.home_count(), next));
                }
            }
            if seen.len() > limit {
                return None;
            }
        }
        Some(false)
    }
}
