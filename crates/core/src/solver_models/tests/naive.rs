//! Naive rules of Klondike and the Yukon family for the [`oracle`]. Every face-up card moves with the
//! cards above it; in Klondike these always make a run.

use super::oracle::{self, Table};
use crate::game::Variant;
use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::solver_models::face::{self, Face, KING, RANKS, rank, suit};

const DECK: usize = 52;
/// The two sides of seven columns, the stock, the waste and the foundations.
const PILES: usize = 20;
const END_OF_PILE: Face = Face::MAX;

#[derive(Clone, Copy)]
pub(in crate::solver_models) struct NaiveRules<'a> {
    /// Whether the second card may be built onto the first.
    pub(in crate::solver_models) fits: &'a dyn Fn(Face, Face) -> bool,
    /// The cards one stock move turns over.
    pub(in crate::solver_models) draw: usize,
    pub(in crate::solver_models) redeals: bool,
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
#[derive(Clone)]
pub(in crate::solver_models) struct Naive {
    columns: [Column; 7],
    stock: Vec<Face>,
    waste: Vec<Face>,
    found: [u8; 4],
}

fn faces<'a>(cards: impl Iterator<Item = &'a TableCard>) -> Vec<Face> {
    cards.map(|card| face::face(card.card)).collect()
}

impl Naive {
    pub(in crate::solver_models) fn from_piles(piles: &[PileSnapshot]) -> Self {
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

    fn successors(&self, rules: NaiveRules) -> Vec<Self> {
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

    fn cards_left(&self) -> usize {
        DECK - self.found.into_iter().map(usize::from).sum::<usize>()
    }

    /// Every pile in one list, each closed by [`END_OF_PILE`].
    fn code(&self) -> Vec<Face> {
        let columns = self
            .columns
            .iter()
            .flat_map(|column| [&column.down, &column.up]);
        let mut code = Vec::with_capacity(DECK + PILES);
        for pile in columns.chain([&self.stock, &self.waste]) {
            code.extend(pile);
            code.push(END_OF_PILE);
        }
        code.extend(self.found);
        code
    }

    /// Whether the position can be won, as [`oracle::can_win`] finds out.
    pub(in crate::solver_models) fn can_win(self, rules: NaiveRules, limit: usize) -> Option<bool> {
        oracle::can_win(self.under(rules), limit)
    }

    fn under(self, rules: NaiveRules) -> NaiveTable {
        NaiveTable {
            position: self,
            rules,
        }
    }
}

/// Along random playouts of `variant`: the naive search has exactly the moves of the engine.
pub(in crate::solver_models) fn check_naive_rules(variant: Variant, rules: NaiveRules) {
    oracle::check_table_rules(variant, |piles| Naive::from_piles(piles).under(rules));
}

struct NaiveTable<'a> {
    position: Naive,
    rules: NaiveRules<'a>,
}

impl Table for NaiveTable<'_> {
    type Key = Vec<Face>;

    fn is_won(&self) -> bool {
        self.position.cards_left() == 0
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let rules = self.rules;
        let positions = self.position.successors(rules).into_iter();
        positions.map(move |position| Self { position, rules })
    }

    fn key_and_cards_left(&self) -> (Vec<Face>, usize) {
        (self.position.code(), self.position.cards_left())
    }
}
