//! The FreeCell position of the solver: up to ten columns and eight cells, and the foundations.

mod parse;

use crate::rules::{EmptyColumn, RunTarget, freecell_run_capacity};
pub(super) use crate::solver_models::board::SUITS;
use crate::solver_models::board::{Columns, Foundations};
use crate::solver_models::face::{self, Face, NONE, RANKS, rank};
use crate::solver_models::hash::PositionHash;
use crate::variant::{FreeCellRules, SINGLE_DECK_SIZE};

pub(super) const MAX_COLUMNS: usize = 10;
pub(super) const MAX_CELLS: usize = 8;
pub(super) const DECK: u8 = SINGLE_DECK_SIZE as u8;
pub(super) const COLUMN_CAPACITY: usize = 24;
const KING_RANK: u8 = RANKS - 1;

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    pub(super) rules: FreeCellRules,
    pub(super) column_count: usize,
    pub(super) cell_count: usize,
    pub(super) columns: Columns<MAX_COLUMNS, COLUMN_CAPACITY>,
    pub(super) cells: [Face; MAX_CELLS],
    pub(super) foundations: Foundations,
}

impl Position {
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
