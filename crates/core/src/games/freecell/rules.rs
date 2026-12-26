//! Validation and execution of FreeCell transfers, including the supermove capacity.

use super::{FOUNDATIONS, FreeCell};
use crate::card::Card;
use crate::game::FreeCellRules;
use crate::games::{check_pile_transfer, split_transfer};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::rules::{self, RunTarget, freecell_run_capacity};

pub(super) fn fits(rules: FreeCellRules, upper: Card, lower: Card) -> bool {
    rules.build().fits(upper, lower)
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
            Move::Stock | Move::Redeal | Move::Remove { .. } | Move::Extract { .. } => {
                Err(MoveError::Unsupported)
            }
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
        let target = if target_is_empty {
            RunTarget::Empty
        } else {
            RunTarget::Occupied
        };
        freecell_run_capacity(self.rules.empty_column(), free_cells, empty_columns, target)
    }

    /// Why `count` cards of `from` cannot go onto `to`, or `Ok` when the move is legal.
    ///
    /// Errors, in order: a missing pile is `NoSuchPile`; a foundation as source is `Unsupported`;
    /// an empty source is `EmptySource`; a count of 0 or above the cards of the pile is
    /// `CountOutOfRange`; cards that are no sequence are `InvalidSequence`; a sequence the target
    /// refuses is `TargetRejects`; a sequence longer than the capacity is `NotEnoughSpace`.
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
        )
        .map_err(|error| match error {
            MoveError::CountOutOfRange { count } if self.holds(from, count) => {
                MoveError::InvalidSequence
            }
            other => other,
        })?;
        self.accepts(from, to, run)?;
        if run.len() > self.move_capacity(to) {
            return Err(MoveError::NotEnoughSpace);
        }
        Ok(())
    }

    /// Whether the column `pile` has `count` cards, at least one, whatever sequence they make.
    fn holds(&self, pile: PileRef, count: u8) -> bool {
        let PileRef::Tableau(index) = pile else {
            return false;
        };
        let cards = self.columns.get(usize::from(index)).map_or(0, Vec::len);
        (1..=cards).contains(&usize::from(count))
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
