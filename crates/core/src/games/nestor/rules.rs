//! Validation and execution of Nestor moves: removing any two available same-rank cards (column
//! tops or single free cards) onto the discard foundation.

use super::{COLUMNS, FREE_CARDS, Nestor};
use crate::card::Card;
use crate::games::parts::PairRule;
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;

impl Nestor {
    pub(super) fn execute(&mut self, mv: Move) -> Result<(), MoveError> {
        match mv {
            Move::Remove { first, second } => self.remove(first, second),
            Move::Stock | Move::Transfer { .. } | Move::Redeal | Move::Extract { .. } => {
                Err(MoveError::Unsupported)
            }
        }
    }

    fn exists(pile: PileRef) -> bool {
        match pile {
            PileRef::Foundation(i) => i == 0,
            PileRef::Tableau(i) => usize::from(i) < COLUMNS,
            PileRef::Cell(i) => usize::from(i) < FREE_CARDS,
            PileRef::Stock | PileRef::Waste | PileRef::Pyramid { .. } => false,
        }
    }

    /// Index of the last occupied reserve card, the only free one when `reserve_row` is on.
    pub(super) fn active_reserve(&self) -> Option<usize> {
        self.free.iter().rposition(Option::is_some)
    }

    fn available_card(&self, pile: PileRef) -> Result<Card, MoveError> {
        if !Self::exists(pile) {
            return Err(MoveError::NoSuchPile(pile));
        }
        match pile {
            PileRef::Tableau(i) => self.columns[usize::from(i)]
                .last()
                .copied()
                .ok_or(MoveError::EmptySource(pile)),
            PileRef::Cell(i) => {
                let index = usize::from(i);
                let card = self.free[index].ok_or(MoveError::EmptySource(pile))?;
                if self.reserve_row && self.active_reserve() != Some(index) {
                    return Err(MoveError::Blocked);
                }
                Ok(card)
            }
            PileRef::Foundation(_) | PileRef::Stock | PileRef::Waste | PileRef::Pyramid { .. } => {
                Err(MoveError::Unsupported)
            }
        }
    }

    fn check_remove(
        &self,
        first: PileRef,
        second: Option<PileRef>,
    ) -> Result<(PileRef, PileRef), MoveError> {
        let first_card = self.available_card(first)?;
        let Some(second) = second else {
            return Err(MoveError::NotAPair);
        };
        let second_card = self.available_card(second)?;
        if first == second || !PairRule::SameRank.matches(first_card, second_card) {
            return Err(MoveError::NotAPair);
        }
        Ok((first, second))
    }

    fn take_card(&mut self, pile: PileRef) -> Option<Card> {
        match pile {
            PileRef::Tableau(i) => self.columns[usize::from(i)].pop(),
            PileRef::Cell(i) => self.free[usize::from(i)].take(),
            PileRef::Foundation(_) | PileRef::Stock | PileRef::Waste | PileRef::Pyramid { .. } => {
                None
            }
        }
    }

    fn remove(&mut self, first: PileRef, second: Option<PileRef>) -> Result<(), MoveError> {
        let (first, second) = self.check_remove(first, second)?;
        if let Some(card) = self.take_card(first) {
            self.foundation.push(card);
        }
        if let Some(card) = self.take_card(second) {
            self.foundation.push(card);
        }
        Ok(())
    }
}
