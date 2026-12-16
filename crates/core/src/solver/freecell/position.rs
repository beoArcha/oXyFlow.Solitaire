//! The FreeCell position of the solver: up to ten columns and eight cells, and the foundations.

use crate::game::FreeCellRules;
use crate::pile::{PileRef, PileSnapshot};
use crate::rules::{EmptyColumn, RunTarget, freecell_run_capacity};
use crate::solver::board::{Columns, Foundations};
use crate::solver::face::{self, Face, NONE, RANKS, rank};
use crate::solver::hash::PositionHash;

pub(super) const MAX_COLUMNS: usize = 10;
pub(super) const MAX_CELLS: usize = 8;
pub(super) const SUITS: usize = 4;
pub(super) const DECK: u8 = 52;
pub(super) const COLUMN_CAPACITY: usize = 24;
const KING_RANK: u8 = RANKS - 1;

#[derive(Clone)]
pub(in crate::solver) struct Position {
    pub(super) rules: FreeCellRules,
    pub(super) column_count: usize,
    pub(super) cell_count: usize,
    pub(super) columns: Columns<MAX_COLUMNS, COLUMN_CAPACITY>,
    pub(super) cells: [Face; MAX_CELLS],
    pub(super) foundations: Foundations,
}

fn valid_piles(rules: FreeCellRules, cell_count: usize, piles: &[PileSnapshot]) -> bool {
    let column_count = rules.column_count();
    rules.takes_cell_count(cell_count)
        && piles.iter().all(|snapshot| match snapshot.pile {
            PileRef::Cell(i) => usize::from(i) < cell_count && snapshot.cards.len() <= 1,
            PileRef::Tableau(i) => usize::from(i) < column_count,
            _ => true,
        })
}

fn read_cells(cell_count: usize, piles: &[PileSnapshot]) -> Option<[Face; MAX_CELLS]> {
    let mut cells = [NONE; MAX_CELLS];
    for (i, slot) in cells[..cell_count].iter_mut().enumerate() {
        let pile = PileRef::Cell(u8::try_from(i).ok()?);
        if let Some(first) = face::cards_of(piles, pile).first() {
            *slot = face::face(first.card);
        }
    }
    Some(cells)
}

impl Position {
    /// Counts contiguous `PileRef::Cell(0..n)` entries in `piles`, `None` if zero, above eight,
    /// or non-contiguous.
    pub(in crate::solver) fn cells_in_piles(piles: &[PileSnapshot]) -> Option<usize> {
        let mut present = [false; MAX_CELLS];
        for snapshot in piles {
            if let PileRef::Cell(i) = snapshot.pile {
                let idx = usize::from(i);
                if idx >= MAX_CELLS || present[idx] {
                    return None;
                }
                present[idx] = true;
            }
        }
        let count = present.iter().filter(|&&on| on).count();
        if count == 0 || !present[..count].iter().all(|&on| on) {
            return None;
        }
        Some(count)
    }

    /// Reads the snapshot of a FreeCell-family game. `None` when it does not look like one.
    pub(in crate::solver) fn from_piles(
        rules: FreeCellRules,
        cell_count: usize,
        piles: &[PileSnapshot],
    ) -> Option<Self> {
        if !valid_piles(rules, cell_count, piles) {
            return None;
        }
        Some(Self {
            rules,
            column_count: rules.column_count(),
            cell_count,
            columns: Columns::from_piles(piles)?,
            cells: read_cells(cell_count, piles)?,
            foundations: Foundations::from_piles(piles)?,
        })
    }

    pub(super) fn top(&self, column: usize) -> Option<Face> {
        self.columns.top(column)
    }

    pub(super) fn fits(&self, upper: Face, lower: Face) -> bool {
        face::fits(self.rules.build(), upper, lower)
    }

    pub(super) fn free_cells(&self) -> usize {
        self.cells[..self.cell_count]
            .iter()
            .filter(|&&cell| cell == NONE)
            .count()
    }

    pub(super) fn first_free_cell(&self) -> Option<usize> {
        self.cells[..self.cell_count]
            .iter()
            .position(|&cell| cell == NONE)
    }

    pub(super) fn first_empty_column(&self) -> Option<usize> {
        (0..self.column_count).find(|&column| self.columns.is_empty(column))
    }

    pub(super) fn empty_columns(&self) -> usize {
        (0..self.column_count)
            .filter(|&column| self.columns.is_empty(column))
            .count()
    }

    /// The length of the longest descending run under `self.rules` at the top of `column`.
    pub(super) fn run_len(&self, column: usize) -> usize {
        let cards = self.columns.cards(column);
        let linked = cards
            .windows(2)
            .rev()
            .take_while(|pair| self.fits(pair[0], pair[1]))
            .count();
        if cards.is_empty() { 0 } else { linked + 1 }
    }

    /// The most cards that move onto a column at once, shared with the engine.
    pub(super) fn capacity(&self, target: RunTarget) -> usize {
        freecell_run_capacity(
            self.rules.empty_column(),
            self.free_cells(),
            self.empty_columns(),
            target,
        )
    }

    pub(super) fn accepts(&self, column: usize, card: Face) -> bool {
        match self.top(column) {
            Some(top) => self.fits(top, card),
            None => match self.rules.empty_column() {
                EmptyColumn::Any => true,
                EmptyColumn::KingOnly => rank(card) == KING_RANK,
            },
        }
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        self.rules == other.rules
            && self.column_count == other.column_count
            && self.cell_count == other.cell_count
            && self.foundations.heights() == other.foundations.heights()
            && self.cells[..self.cell_count] == other.cells[..other.cell_count]
            && self.columns.same(&other.columns)
    }

    pub(super) fn is_won(&self) -> bool {
        self.foundations.are_full()
    }

    pub(super) fn key(&self) -> u128 {
        let mut hash = PositionHash::new();
        self.columns.feed_active(self.column_count, &mut hash);
        let mut cells = self.cells;
        cells[..self.cell_count].sort_unstable();
        hash.feed_bytes(&cells[..self.cell_count]);
        self.foundations.feed(&mut hash);
        hash.key()
    }
}
