//! The dead test of Spider judged by the oracle of `tests/oracle.rs`, with naive rules on small
//! constructed tables: no real game gets there in a few random moves.

use super::Position;
use crate::game::{SuitCount, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver_models::face::{Face, KING, cards_of, face, rank, suit};
use crate::solver_models::search::run_pruned;
use crate::solver_models::tests::{
    NO_HOOKS, Table, Tally, can_win, check_table_rules, pile, run_of,
};

const COLUMNS: u8 = 10;
const RUN: usize = 13;
const RUNS_TO_WIN: usize = 8;
const RUNS_HOME: u8 = 7;
/// One deal of the stock: the rest of the last run lies on the table.
const STOCK_CARDS: usize = 10;
const CONSTRUCTED_TABLES: u64 = 30;
const MODEL_BUDGET: u64 = 1_000;
const END_OF_PILE: Face = Face::MAX;
const LEAST: Tally = Tally {
    won: 0,
    lost: 30,
    dead: 30,
};

#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Column {
    down: Vec<Face>,
    up: Vec<Face>,
}

impl Column {
    /// The cards of the same suit that end the column, each one rank below the last.
    fn run_length(&self) -> usize {
        let fits = |pair: &&[Face]| pair[0] == pair[1] + 1 && suit(pair[0]) == suit(pair[1]);
        let linked = self.up.windows(2).rev().take_while(fits).count();
        linked + usize::from(!self.up.is_empty())
    }

    fn cut(&mut self, count: usize) -> Vec<Face> {
        let run = self.up.split_off(self.up.len() - count);
        if self.up.is_empty() {
            self.up.extend(self.down.pop());
        }
        run
    }
}

#[derive(Clone)]
struct SpiderTable {
    columns: Vec<Column>,
    stock: Vec<Face>,
    home: usize,
}

impl SpiderTable {
    fn from_piles(piles: &[PileSnapshot]) -> Self {
        let faces = |pile, face_up| -> Vec<Face> {
            let cards = cards_of(piles, pile).iter();
            let cards = cards.filter(|card| card.face_up == face_up);
            cards.map(|card| face(card.card)).collect()
        };
        let column = |index| Column {
            down: faces(PileRef::Tableau(index), false),
            up: faces(PileRef::Tableau(index), true),
        };
        let is_home = |snapshot: &&PileSnapshot| {
            matches!(snapshot.pile, PileRef::Foundation(_)) && !snapshot.cards.is_empty()
        };
        Self {
            columns: (0..COLUMNS).map(column).collect(),
            stock: faces(PileRef::Stock, false),
            home: piles.iter().filter(is_home).count(),
        }
    }

    fn collect_run(&mut self, at: usize) {
        let column = &mut self.columns[at];
        let first_of_run = column.up.len().checked_sub(RUN);
        if first_of_run.is_some_and(|first| rank(column.up[first]) == KING)
            && column.run_length() >= RUN
        {
            column.cut(RUN);
            self.home += 1;
        }
    }

    fn dealt(&self) -> Option<Self> {
        let mut next = self.clone();
        if next.stock.is_empty() || next.columns.iter().any(|column| column.up.is_empty()) {
            return None;
        }
        for column in &mut next.columns {
            column.up.extend(next.stock.pop());
        }
        (0..next.columns.len()).for_each(|at| next.collect_run(at));
        Some(next)
    }

    fn moved(&self, from: usize, to: usize, count: usize) -> Option<Self> {
        let mut next = self.clone();
        let run = next.columns[from].cut(count);
        let onto = self.columns[to].up.last();
        if from == to || onto.is_some_and(|&top| rank(top) != rank(run[0]) + 1) {
            return None;
        }
        next.columns[to].up.extend(run);
        next.collect_run(to);
        Some(next)
    }
}

impl Table for SpiderTable {
    type Key = Vec<Face>;

    fn is_won(&self) -> bool {
        self.home == RUNS_TO_WIN
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let columns = self.columns.len();
        let moves = (0..columns).flat_map(move |from| {
            let counts = 1..=self.columns[from].run_length();
            counts.flat_map(move |count| {
                (0..columns).filter_map(move |to| self.moved(from, to, count))
            })
        });
        self.dealt().into_iter().chain(moves)
    }

    /// The columns keep their order, because the stock deals onto them in order.
    fn key_and_cards_left(&self) -> (Vec<Face>, usize) {
        let piles = self
            .columns
            .iter()
            .flat_map(|column| [&column.down, &column.up]);
        let mut code = Vec::new();
        for pile in piles.chain([&self.stock]) {
            code.extend(pile);
            code.push(END_OF_PILE);
        }
        (code, RUN * (RUNS_TO_WIN - self.home))
    }
}

#[test]
fn the_constructed_tables_have_the_engine_rules() {
    check_table_rules(Variant::Spider(SuitCount::Four), SpiderTable::from_piles);
}

/// Seven runs home, ten cards of the last one in the stock and three on the table, the lowest
/// card of a column face down when there is another on it.
fn constructed_table(seed: u64) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed);
    let mut below =
        |bound: usize| usize::try_from(rng.below(u64::try_from(bound).unwrap())).unwrap();
    let last_run = run_of('S', 1);
    let mut deck: Vec<&str> = last_run.split(' ').collect();
    for i in (1..deck.len()).rev() {
        deck.swap(i, below(i + 1));
    }
    let (stock, table) = deck.split_at(STOCK_CARDS);
    let mut columns = vec![Vec::new(); usize::from(COLUMNS)];
    for &card in table {
        columns[below(4)].push(card);
    }
    let home = (0..RUNS_HOME).map(|i| pile(PileRef::Foundation(i), "", &run_of('S', 1)));
    let mut piles: Vec<PileSnapshot> = home.collect();
    piles.push(pile(PileRef::Stock, &stock.join(" "), ""));
    for (column, cards) in (0..).zip(columns) {
        let (down, up) = cards.split_at(cards.len().saturating_sub(1).min(1));
        piles.push(pile(
            PileRef::Tableau(column),
            &down.join(" "),
            &up.join(" "),
        ));
    }
    piles
}

#[test]
fn a_stock_that_can_never_be_dealt_is_lost() {
    let mut tally = Tally::default();
    for seed in 0..CONSTRUCTED_TABLES {
        let piles = constructed_table(seed);
        let position = Position::from_piles(&piles).unwrap();
        let truth = can_win(SpiderTable::from_piles(&piles), usize::MAX).unwrap();
        let searched = run_pruned(&position, MODEL_BUDGET, NO_HOOKS, super::search_multi);
        tally.judge_model(&format!("seed {seed}"), truth, &position, &searched.outcome);
    }
    tally.assert_at_least(LEAST, "a stock that can never be dealt");
}
