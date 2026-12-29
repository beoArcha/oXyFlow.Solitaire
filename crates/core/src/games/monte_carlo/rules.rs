//! Validation and execution of Monte Carlo moves: removing adjacent matching pairs onto the
//! discard foundation, and closing gaps in reading order while refilling open slots from the
//! stock.

use super::{COLS, GRID_SIZE, MonteCarlo, ROWS};
use crate::card::Card;
use crate::games::parts::Grid;
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;

impl MonteCarlo {
    pub(super) fn execute(&mut self, mv: Move) -> Result<(), MoveError> {
        match mv {
            Move::Stock => self.consolidate(),
            Move::Remove { first, second } => self.remove(first, second),
            Move::Transfer { .. } | Move::Redeal | Move::Extract { .. } => {
                Err(MoveError::Unsupported)
            }
        }
    }

    /// Whether closing gaps and refilling open slots from the stock is currently legal.
    pub(super) fn can_consolidate(&self) -> bool {
        !self.auto_close && self.grid.can_close_or_fill(!self.stock.is_empty())
    }

    fn consolidate(&mut self) -> Result<(), MoveError> {
        if !self.can_consolidate() {
            return Err(if self.stock.is_empty() {
                MoveError::StockEmpty
            } else {
                MoveError::TargetRejects
            });
        }
        let stock = &mut self.stock;
        self.grid.close_gaps_and_fill(|| stock.pop());
        Ok(())
    }

    fn exists(pile: PileRef) -> bool {
        match pile {
            PileRef::Stock => true,
            PileRef::Foundation(i) => i == 0,
            PileRef::Tableau(i) => usize::from(i) < GRID_SIZE,
            PileRef::Waste | PileRef::Cell(_) | PileRef::Pyramid { .. } => false,
        }
    }

    fn grid_slot(&self, pile: PileRef) -> Result<(usize, Card), MoveError> {
        if !Self::exists(pile) {
            return Err(MoveError::NoSuchPile(pile));
        }
        let PileRef::Tableau(i) = pile else {
            return Err(MoveError::Unsupported);
        };
        let index = usize::from(i);
        let card = self.grid.get(index).ok_or(MoveError::EmptySource(pile))?;
        Ok((index, card))
    }

    fn check_remove(
        &self,
        first: PileRef,
        second: Option<PileRef>,
    ) -> Result<(usize, Option<usize>), MoveError> {
        let (first_idx, first_card) = self.grid_slot(first)?;
        let Some(second) = second else {
            return self
                .pair_rule
                .removes_alone(first_card)
                .then_some((first_idx, None))
                .ok_or(MoveError::NotAPair);
        };
        let (second_idx, second_card) = self.grid_slot(second)?;
        if first_idx == second_idx {
            return Err(MoveError::NotAPair);
        }
        if !Grid::<ROWS, COLS>::are_adjacent(first_idx, second_idx) {
            return Err(MoveError::TargetRejects);
        }
        if !self.pair_rule.matches(first_card, second_card) {
            return Err(MoveError::NotAPair);
        }
        Ok((first_idx, Some(second_idx)))
    }

    fn remove(&mut self, first: PileRef, second: Option<PileRef>) -> Result<(), MoveError> {
        let (first_idx, second_idx) = self.check_remove(first, second)?;
        if let Some(card) = self.grid.take(first_idx) {
            self.foundation.push(card);
        }
        if let Some(idx) = second_idx
            && let Some(card) = self.grid.take(idx)
        {
            self.foundation.push(card);
        }
        if self.auto_close {
            let stock = &mut self.stock;
            self.grid.close_gaps_and_fill(|| stock.pop());
        }
        Ok(())
    }
}
