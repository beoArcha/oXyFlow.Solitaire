//! Validation and execution of FreeCell transfers, including the supermove capacity.

use super::{EmptyColumn, FOUNDATIONS, FreeCell};
use crate::card::Card;
use crate::game::FreeCellRules;
use crate::games::{check_pile_transfer, split_transfer};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::rules;

/// Largest run that can move at once: `(free_cells + 1) × 2^(empty_columns)` (excluding an empty
/// target column) when empty columns take any card, or `free_cells + 1` when empty columns take
/// kings only (empty columns do not raise it).
pub(crate) fn freecell_run_capacity(
    rules: FreeCellRules,
    free_cells: usize,
    empty_columns: usize,
    target_is_empty: bool,
) -> usize {
    match rules.empty_column() {
        EmptyColumn::Any => {
            let usable_empties = empty_columns.saturating_sub(usize::from(target_is_empty));
            let doubling = u32::try_from(usable_empties)
                .ok()
                .and_then(|shift| 1usize.checked_shl(shift))
                .unwrap_or(usize::MAX);
            (free_cells + 1).saturating_mul(doubling)
        }
        EmptyColumn::KingOnly => free_cells + 1,
    }
}

pub(super) fn fits(rules: FreeCellRules, upper: Card, lower: Card) -> bool {
    match rules {
        FreeCellRules::Classic => rules::fits_alternating(upper, lower),
        FreeCellRules::BakersGame | FreeCellRules::EightOff | FreeCellRules::SeahavenTowers => {
            rules::fits_same_suit(upper, lower)
        }
    }
}

/// The longest descending run under `rules` at the top of a column, as a suffix of it.
fn movable_run(rules: FreeCellRules, column: &[Card]) -> &[Card] {
    let joined = column
        .windows(2)
        .rev()
        .take_while(|pair| matches!(pair, [upper, lower] if fits(rules, *upper, *lower)))
        .count();
    let start = column.len().saturating_sub(joined + 1);
    column.get(start..).unwrap_or_default()
}

fn too_many(count: usize) -> MoveError {
    MoveError::CountOutOfRange {
        count: u8::try_from(count).unwrap_or(u8::MAX),
    }
}

impl FreeCell {
    pub(super) fn execute(&mut self, mv: Move) -> Result<(), MoveError> {
        match mv {
            Move::Transfer { from, to, count } => self.transfer(from, to, count),
            Move::Stock | Move::Remove { .. } => Err(MoveError::Unsupported),
        }
    }

    fn exists(&self, pile: PileRef) -> bool {
        match pile {
            PileRef::Foundation(i) => usize::from(i) < FOUNDATIONS,
            PileRef::Cell(i) => usize::from(i) < self.cell_count,
            PileRef::Tableau(i) => usize::from(i) < self.column_count,
            PileRef::Stock | PileRef::Waste | PileRef::Pyramid { .. } => false,
        }
    }

    /// The cards of `pile` that may leave it: the top card of a cell, the longest valid run at the
    /// top of a column. Foundations never give cards back.
    pub(super) fn movable(&self, pile: PileRef) -> Result<&[Card], MoveError> {
        match pile {
            PileRef::Cell(i) => self
                .cells
                .get(..self.cell_count)
                .and_then(|cells| cells.get(usize::from(i)))
                .map(Vec::as_slice)
                .ok_or(MoveError::NoSuchPile(pile)),
            PileRef::Tableau(i) => self
                .columns
                .get(..self.column_count)
                .and_then(|columns| columns.get(usize::from(i)))
                .map(Vec::as_slice)
                .map(|column| movable_run(self.rules, column))
                .ok_or(MoveError::NoSuchPile(pile)),
            PileRef::Foundation(_) => Err(MoveError::Unsupported),
            PileRef::Stock | PileRef::Waste | PileRef::Pyramid { .. } => {
                Err(MoveError::NoSuchPile(pile))
            }
        }
    }

    /// The largest number of cards that can move onto `to` at once.
    pub(super) fn move_capacity(&self, to: PileRef) -> usize {
        let free_cells = self.cells[..self.cell_count]
            .iter()
            .filter(|cell| cell.is_empty())
            .count();
        let empty_columns = self.columns[..self.column_count]
            .iter()
            .filter(|column| column.is_empty())
            .count();
        let target_is_empty = matches!(
            to,
            PileRef::Tableau(i)
                if self.columns[..self.column_count]
                    .get(usize::from(i))
                    .is_some_and(Vec::is_empty)
        );
        freecell_run_capacity(self.rules, free_cells, empty_columns, target_is_empty)
    }

    /// Why `count` cards of `from` cannot go onto `to`, or `Ok` when the move is legal.
    ///
    /// Errors, in order: a missing pile is `NoSuchPile`; a foundation as source is `Unsupported`;
    /// an empty source is `EmptySource`; a count of 0 or above the movable cards is
    /// `CountOutOfRange`; a sequence the target refuses is `TargetRejects`; a sequence longer than
    /// the capacity is `NotEnoughSpace`.
    pub(super) fn check_transfer(
        &self,
        from: PileRef,
        to: PileRef,
        count: u8,
    ) -> Result<(), MoveError> {
        let run = check_pile_transfer(
            from,
            to,
            count,
            |pile| self.exists(pile),
            |pile| self.movable(pile),
        )?;
        self.accepts(from, to, run)?;
        if run.len() > self.move_capacity(to) {
            return Err(MoveError::NotEnoughSpace);
        }
        Ok(())
    }

    fn accepts(&self, from: PileRef, to: PileRef, run: &[Card]) -> Result<(), MoveError> {
        let [first, ..] = *run else {
            return Err(MoveError::TargetRejects);
        };
        if to == from {
            return Err(MoveError::TargetRejects);
        }
        match to {
            PileRef::Foundation(i) => self.accepts_foundation(i, first, run.len()),
            PileRef::Cell(i) => self.accepts_cell(from, i, run.len()),
            PileRef::Tableau(i) => self.accepts_tableau(i, first),
            PileRef::Stock | PileRef::Waste | PileRef::Pyramid { .. } => {
                Err(MoveError::TargetRejects)
            }
        }
    }

    fn accepts_foundation(&self, index: u8, first: Card, count: usize) -> Result<(), MoveError> {
        if count != 1 {
            return Err(too_many(count));
        }
        let fits = self
            .foundations
            .get(usize::from(index))
            .is_some_and(|pile| rules::builds_foundation_up(pile, first));
        fits.then_some(()).ok_or(MoveError::TargetRejects)
    }

    fn accepts_cell(&self, from: PileRef, index: u8, count: usize) -> Result<(), MoveError> {
        if count != 1 {
            return Err(too_many(count));
        }
        let empty = self
            .cells
            .get(..self.cell_count)
            .and_then(|cells| cells.get(usize::from(index)))
            .is_some_and(Vec::is_empty);
        (!matches!(from, PileRef::Cell(_)) && empty)
            .then_some(())
            .ok_or(MoveError::TargetRejects)
    }

    fn accepts_tableau(&self, index: u8, first: Card) -> Result<(), MoveError> {
        let fits = self
            .columns
            .get(..self.column_count)
            .and_then(|columns| columns.get(usize::from(index)))
            .is_some_and(|column| match column.last() {
                Some(&top) => fits(self.rules, top, first),
                None => self.rules.accepts_on_empty(first),
            });
        fits.then_some(()).ok_or(MoveError::TargetRejects)
    }

    fn open_mut(&mut self, pile: PileRef) -> Option<&mut Vec<Card>> {
        match pile {
            PileRef::Foundation(i) => self.foundations.get_mut(usize::from(i)),
            PileRef::Cell(i) => self
                .cells
                .get_mut(..self.cell_count)
                .and_then(|cells| cells.get_mut(usize::from(i))),
            PileRef::Tableau(i) => self
                .columns
                .get_mut(..self.column_count)
                .and_then(|columns| columns.get_mut(usize::from(i))),
            PileRef::Stock | PileRef::Waste | PileRef::Pyramid { .. } => None,
        }
    }

    fn transfer(&mut self, from: PileRef, to: PileRef, count: u8) -> Result<(), MoveError> {
        self.check_transfer(from, to, count)?;
        split_transfer(self, from, to, count, Self::open_mut);
        Ok(())
    }
}
