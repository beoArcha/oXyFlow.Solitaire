//! Plain reference search for Monte Carlo, written directly from the game rules (a 5x5 grid of
//! ranks and a stock stack, with no pruning, no pair ordering and no solver model). Every later
//! solver part is compared with it.

use crate::game::{Game, MonteCarloRules, Variant, deal};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::tests::{Table, can_win, check_table_rules};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

const ROWS: usize = 5;
const COLS: usize = 5;
const GRID_SIZE: usize = ROWS * COLS;
pub(super) const CLASSIC: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);
pub(super) const PINNED_SEEDS: usize = 200;

/// Proven winnability of Monte Carlo Classic (default options) for seeds `0..200`, established by
/// the unpruned [`ReferenceTable`] search (174 winnable, 26 unwinnable, 0 unknown; worst seed 98
/// at 58,747 visited states).
#[rustfmt::skip]
pub(super) const CLASSIC_VERDICTS: [bool; PINNED_SEEDS] = [
    true,  true,  false, true,  true,  true,  true,  true,  true,  false,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  false,
    true,  true,  true,  true,  true,  true,  true,  false, true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  false, true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  false, true,  true,  true,
    true,  true,  true,  true,  false, true,  true,  true,  false, true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  false, false, true,  true,  true,  false, true,  true,
    false, true,  true,  true,  false, true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  false, true,  true,  true,
    true,  false, true,  true,  true,  true,  true,  false, false, true,
    true,  true,  false, true,  true,  true,  true,  false, false, true,
    true,  true,  false, false, true,  true,  true,  true,  true,  true,
    true,  true,  false, true,  true,  true,  false, true,  true,  true,
    true,  true,  false, true,  true,  true,  true,  true,  false, true,
];

/// Literal table state of Monte Carlo Classic: 25 grid slots (each holding a rank `0..13` or
/// empty) and the face-down stock (bottom to top, drawn from the end).
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct ReferenceTable {
    grid: [Option<u8>; GRID_SIZE],
    stock: Vec<u8>,
}

impl ReferenceTable {
    pub(super) fn from_piles(piles: &[PileSnapshot]) -> Self {
        let mut grid = [None; GRID_SIZE];
        let mut stock = Vec::new();
        for snapshot in piles {
            match snapshot.pile {
                PileRef::Stock => {
                    stock = snapshot
                        .cards
                        .iter()
                        .map(|tc| tc.card.rank.index())
                        .collect();
                }
                PileRef::Tableau(slot) if usize::from(slot) < GRID_SIZE => {
                    grid[usize::from(slot)] = snapshot.cards.first().map(|tc| tc.card.rank.index());
                }
                _ => {}
            }
        }
        Self { grid, stock }
    }

    fn cards_left(&self) -> usize {
        self.stock.len() + self.grid.iter().flatten().count()
    }

    fn can_consolidate(&self) -> bool {
        let mut saw_empty = false;
        let mut has_gap = false;
        for slot in self.grid {
            if slot.is_none() {
                saw_empty = true;
            } else if saw_empty {
                has_gap = true;
            }
        }
        has_gap || (!self.stock.is_empty() && saw_empty)
    }

    fn consolidated(&self) -> Self {
        let mut next_grid = [None; GRID_SIZE];
        let mut next_stock = self.stock.clone();
        let mut write = 0;
        for card in self.grid.into_iter().flatten() {
            next_grid[write] = Some(card);
            write += 1;
        }
        while write < GRID_SIZE {
            let Some(card) = next_stock.pop() else {
                break;
            };
            next_grid[write] = Some(card);
            write += 1;
        }
        Self {
            grid: next_grid,
            stock: next_stock,
        }
    }

    fn legal_transitions(&self) -> Vec<(Move, Self)> {
        let mut out = Vec::new();
        for first in 0..GRID_SIZE {
            let Some(rank_a) = self.grid[first] else {
                continue;
            };
            let (r1, c1) = (first / COLS, first % COLS);
            for second in (first + 1)..GRID_SIZE {
                let Some(rank_b) = self.grid[second] else {
                    continue;
                };
                let (r2, c2) = (second / COLS, second % COLS);
                if r1.abs_diff(r2) <= 1 && c1.abs_diff(c2) <= 1 && rank_a == rank_b {
                    let mut next = self.clone();
                    next.grid[first] = None;
                    next.grid[second] = None;
                    let mv = Move::Remove {
                        first: PileRef::Tableau(u8::try_from(first).unwrap()),
                        second: Some(PileRef::Tableau(u8::try_from(second).unwrap())),
                    };
                    out.push((mv, next));
                }
            }
        }
        if self.can_consolidate() {
            out.push((Move::Stock, self.consolidated()));
        }
        out
    }
}

impl Table for ReferenceTable {
    type Key = Self;

    fn is_won(&self) -> bool {
        self.stock.is_empty() && self.grid.iter().all(Option::is_none)
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        self.legal_transitions().into_iter().map(|(_, next)| next)
    }

    fn key_and_cards_left(&self) -> (Self, usize) {
        (self.clone(), self.cards_left())
    }
}

/// Plain complete search with full `(grid, stock)` visited keys. Returns `Some(Ok(moves))` if
/// winnable, `Some(Err(()))` if exhausted without a win, or `None` if `limit` is exceeded.
pub(super) fn search_reference(
    start: ReferenceTable,
    limit: usize,
) -> (Option<Result<Vec<Move>, ()>>, usize) {
    if start.is_won() {
        return (Some(Ok(Vec::new())), 1);
    }
    let mut seen = HashSet::from([start.clone()]);
    let mut open = BinaryHeap::from([(Reverse(start.cards_left()), 0usize)]);
    let mut nodes: Vec<(ReferenceTable, Option<(usize, Move)>)> = vec![(start, None)];
    while let Some((_, at)) = open.pop() {
        let transitions = nodes[at].0.legal_transitions();
        for (mv, next) in transitions {
            if next.is_won() {
                let mut moves = vec![mv];
                let mut cur = at;
                while let Some((parent, step_mv)) = nodes[cur].1 {
                    moves.push(step_mv);
                    cur = parent;
                }
                moves.reverse();
                return (Some(Ok(moves)), seen.len());
            }
            let left = next.cards_left();
            if seen.insert(next.clone()) {
                let id = nodes.len();
                nodes.push((next, Some((at, mv))));
                open.push((Reverse(left), id));
            }
        }
        if seen.len() > limit {
            return (None, seen.len());
        }
    }
    (Some(Err(())), seen.len())
}

/// Wrapper around the real engine `Box<dyn Game>` with an exact slot-preserving key (unlike the
/// shared `Table for Box<dyn Game>`, which sorts interchangeable tableau columns).
struct ExactEngineTable(Box<dyn Game>);

impl Table for ExactEngineTable {
    type Key = ReferenceTable;

    fn is_won(&self) -> bool {
        self.0.is_won()
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let moves = self.0.legal_moves();
        moves.into_iter().map(|mv| {
            let mut next = self.0.fork();
            next.apply(mv).unwrap();
            Self(next)
        })
    }

    fn key_and_cards_left(&self) -> (ReferenceTable, usize) {
        let key = ReferenceTable::from_piles(&self.0.piles());
        let left = key.cards_left();
        (key, left)
    }
}

#[test]
fn reference_table_matches_engine_rules() {
    check_table_rules(CLASSIC, ReferenceTable::from_piles);
}

#[test]
fn pinned_verdicts_match_plain_reference_search() {
    for (seed, &expected) in CLASSIC_VERDICTS.iter().enumerate() {
        let seed = u64::try_from(seed).unwrap();
        let game = deal(CLASSIC, seed);
        let table = ReferenceTable::from_piles(&game.piles());
        let (result, _) = search_reference(table, 100_000);
        match result {
            Some(Ok(moves)) => {
                assert!(expected, "seed {seed} won but was pinned unwinnable");
                let mut replay = deal(CLASSIC, seed);
                for mv in moves {
                    replay.apply(mv).unwrap();
                }
                assert!(replay.is_won(), "seed {seed} winning line did not replay");
            }
            Some(Err(())) => {
                assert!(!expected, "seed {seed} exhausted but was pinned winnable");
            }
            None => panic!("seed {seed} exceeded reference limit"),
        }
    }
}

#[test]
fn small_unwinnable_seeds_are_exhausted_directly_on_real_engine() {
    let small_unwinnable = [
        2u64, 19, 27, 47, 84, 88, 122, 127, 146, 157, 158, 162, 167, 172, 182, 186, 198,
    ];
    for seed in small_unwinnable {
        assert!(!CLASSIC_VERDICTS[usize::try_from(seed).unwrap()]);
        let verdict = can_win(ExactEngineTable(deal(CLASSIC, seed)), 1_000);
        assert_eq!(verdict, Some(false), "real engine disagreed on seed {seed}");
    }
}

#[test]
#[ignore = "exhaustive real-engine cross-check of all 26 unwinnable pinned seeds"]
fn all_unwinnable_pinned_seeds_are_exhausted_directly_on_real_engine() {
    for (seed, &expected) in CLASSIC_VERDICTS.iter().enumerate() {
        if expected {
            continue;
        }
        let seed = u64::try_from(seed).unwrap();
        let verdict = can_win(ExactEngineTable(deal(CLASSIC, seed)), 50_000);
        assert_eq!(verdict, Some(false), "real engine disagreed on seed {seed}");
    }
}
