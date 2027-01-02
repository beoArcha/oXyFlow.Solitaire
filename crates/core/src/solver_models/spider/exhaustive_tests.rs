//! Spider judged by the oracle of `tests/oracle.rs`, with naive rules on small constructed tables:
//! no real game gets there in a few random moves. One part has a stock that can never be dealt,
//! for the dead test; the other has one that can, so that the place of every column matters.

use super::Position;
use crate::game::{GameOptions, SuitCount, Variant};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver::{SolveBudget, Verdict, solve_from_piles};
use crate::solver_models::face::{Face, KING, cards_of, face, rank, suit};
use crate::solver_models::search::{
    Hooks, Outcome, QuickPass, Strategy, run, run_pruned, run_quick_then_complete,
};
use crate::solver_models::tests::{
    NO_HOOKS, Table, Tally, can_win, check_table_rules, pile, run_of,
};
use std::cell::Cell;

const COLUMNS: u8 = 10;
const RUN: usize = 13;
const RUNS_TO_WIN: usize = 8;
const RUNS_HOME: u8 = 7;
/// One deal of the stock: the rest of the last run lies on the table.
const STOCK_CARDS: usize = 10;
const CONSTRUCTED_TABLES: u64 = 30;
const MODEL_BUDGET: u64 = 1_000;
const ONE_SUIT_BUDGET: u64 = 60_000;
const ORACLE_LIMIT: usize = 2_000;
/// The runs home and the seed of a [`table_before_the_last_deal`] that is lost. Few random tables
/// are, so these were searched for.
const LOST_BEFORE_THE_LAST_DEAL: [(u8, u64); 10] = [
    (5, 7_897),
    (5, 14_524),
    (4, 1_060),
    (4, 2_680),
    (4, 14_662),
    (3, 175),
    (3, 717),
    (2, 217),
    (2, 435),
    (2, 461),
];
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

    /// The table after an engine move, or `None` when the rules forbid it.
    fn played(&self, mv: Move) -> Option<Self> {
        match mv {
            Move::Stock => self.dealt(),
            Move::Transfer {
                from: PileRef::Tableau(from),
                to: PileRef::Tableau(to),
                count,
            } => {
                let (from, to, count) = (usize::from(from), usize::from(to), usize::from(count));
                let is_run = (1..=self.columns[from].run_length()).contains(&count);
                is_run.then(|| self.moved(from, to, count)).flatten()
            }
            _ => None,
        }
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

/// Five runs home, every card on the table face up and one deal left in the stock.
fn last_deal_onto_matching_columns() -> Vec<PileSnapshot> {
    let columns = [
        "8S 7S",
        "8S",
        "8S AS",
        "6S 4S 10S",
        "2S QS 2S 10S",
        "4S QS 2S AS 5S",
        "4S 5S 7S 3S",
        "9S 7S 5S",
        "KS KS",
        "QS 9S 10S",
    ];
    let home = (0..5).map(|i| pile(PileRef::Foundation(i), "", &run_of('S', 1)));
    let mut piles: Vec<PileSnapshot> = home.collect();
    piles.push(pile(PileRef::Stock, "3S AS JS JS JS 3S 6S 9S 6S KS", ""));
    let columns = (0..).zip(columns);
    piles.extend(columns.map(|(column, cards)| pile(PileRef::Tableau(column), "", cards)));
    piles
}

#[test]
fn a_win_that_needs_a_column_in_its_own_place_is_found() {
    let piles = last_deal_onto_matching_columns();
    let verdict = solve_from_piles(
        Variant::Spider(SuitCount::One),
        GameOptions::DEFAULT,
        &piles,
        None,
        SolveBudget::default_for(Variant::Spider(SuitCount::One)),
    );
    let Verdict::Winnable { moves } = verdict else {
        panic!("{verdict:?}");
    };
    let start = SpiderTable::from_piles(&piles);
    let end = moves.iter().try_fold(start, |table, &mv| table.played(mv));
    assert!(end.is_some_and(|table| table.is_won()), "{moves:?}");
}

#[test]
fn only_the_quick_search_gives_up_the_table_that_needs_a_column_in_its_place() {
    let position = Position::from_piles(&last_deal_onto_matching_columns()).unwrap();
    let quick = position.quick().unwrap();
    let missed = run(Strategy::DepthFirst, &quick, MODEL_BUDGET, NO_HOOKS);
    assert!(matches!(missed.outcome, Outcome::Exhausted(_)));
    let both = run_quick_then_complete(&position, ONE_SUIT_BUDGET, NO_HOOKS);
    assert!(matches!(both.outcome, Outcome::Won(_)));
    let cut = run_quick_then_complete(&position, both.nodes - 1, NO_HOOKS);
    assert!(matches!(cut.outcome, Outcome::OutOfBudget));
    assert_eq!(cut.nodes, both.nodes - 1);
}

/// The signal is asked once in the short quick search, once after it, and then in the complete one.
#[test]
fn a_stop_after_the_quick_search_leaves_the_table_undecided() {
    let position = Position::from_piles(&last_deal_onto_matching_columns()).unwrap();
    let quick = position.quick().unwrap();
    let quick_nodes = run(Strategy::DepthFirst, &quick, MODEL_BUDGET, NO_HOOKS).nodes;
    for (last, nodes) in [(2, quick_nodes), (3, quick_nodes + 1)] {
        let asked = Cell::new(0);
        let hooks = Hooks {
            finish: &|_| None,
            stop: &|| {
                asked.set(asked.get() + 1);
                asked.get() >= last
            },
        };
        let searched = run_quick_then_complete(&position, ONE_SUIT_BUDGET, hooks);
        assert!(matches!(searched.outcome, Outcome::Stopped), "{last}");
        assert_eq!((asked.get(), searched.nodes), (last, nodes));
    }
}

#[test]
fn a_table_without_a_stock_needs_no_second_search() {
    let mut piles = last_deal_onto_matching_columns();
    piles.retain(|snapshot| snapshot.pile != PileRef::Stock);
    assert!(Position::from_piles(&piles).unwrap().quick().is_none());
}

/// `home` runs home, ten of the other cards in the stock and the rest on the table, face up and at
/// least one in every column, so that the stock can be dealt at once.
fn table_before_the_last_deal(seed: u64, home: u8) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed);
    let mut below =
        |bound: usize| usize::try_from(rng.below(u64::try_from(bound).unwrap())).unwrap();
    let run = run_of('S', 1);
    let mut deck: Vec<&str> = (home..8).flat_map(|_| run.split(' ')).collect();
    for i in (1..deck.len()).rev() {
        deck.swap(i, below(i + 1));
    }
    let (stock, table) = deck.split_at(STOCK_CARDS);
    let mut columns = vec![Vec::new(); usize::from(COLUMNS)];
    for (at, &card) in table.iter().enumerate() {
        let column = if at < columns.len() {
            at
        } else {
            below(columns.len())
        };
        columns[column].push(card);
    }
    let home = (0..home).map(|i| pile(PileRef::Foundation(i), "", &run));
    let mut piles: Vec<PileSnapshot> = home.collect();
    piles.push(pile(PileRef::Stock, &stock.join(" "), ""));
    let columns = (0..).zip(columns);
    piles.extend(columns.map(|(at, cards)| pile(PileRef::Tableau(at), "", &cards.join(" "))));
    piles
}

/// The quick search is exhausted on each of these tables, and so is the complete one.
#[test]
fn a_loss_with_a_stock_to_deal_is_proved_by_the_complete_search() {
    for (home, seed) in LOST_BEFORE_THE_LAST_DEAL {
        let context = format!("{home} runs home, seed {seed}");
        let piles = table_before_the_last_deal(seed, home);
        let position = Position::from_piles(&piles).unwrap();
        let quick = position.quick().unwrap();
        let first = run(Strategy::DepthFirst, &quick, ONE_SUIT_BUDGET, NO_HOOKS);
        assert!(matches!(first.outcome, Outcome::Exhausted(_)), "{context}");
        let both = run_quick_then_complete(&position, ONE_SUIT_BUDGET, NO_HOOKS);
        assert!(matches!(both.outcome, Outcome::Exhausted(_)), "{context}");
        assert!(both.nodes > first.nodes, "{context}");
        let truth = can_win(SpiderTable::from_piles(&piles), ORACLE_LIMIT);
        assert_eq!(truth, Some(false), "{context}");
    }
}
