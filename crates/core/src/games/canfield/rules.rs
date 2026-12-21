//! Validation and execution of Canfield moves, including immediate refill of an emptied column
//! from the reserve.

use super::{COLUMNS, Canfield, FOUNDATIONS};
use crate::card::Card;
use crate::games::{check_pile_transfer, split_transfer};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::rules;

impl Canfield {
    pub(super) fn execute(&mut self, mv: Move) -> Result<(), MoveError> {
        match mv {
            Move::Stock => self.talon.draw_or_recycle(),
            Move::Transfer { from, to, count } => self.transfer(from, to, count),
            Move::Remove { .. } | Move::Redeal | Move::Extract { .. } => {
                Err(MoveError::Unsupported)
            }
        }
    }

    fn exists(&self, pile: PileRef) -> bool {
        match pile {
            PileRef::Stock | PileRef::Waste => true,
            PileRef::Cell(0) => true,
            PileRef::Foundation(i) => usize::from(i) < FOUNDATIONS,
            PileRef::Tableau(i) => usize::from(i) < COLUMNS,
            PileRef::Cell(_) | PileRef::Pyramid { .. } => false,
        }
    }

    pub(super) fn column(&self, pile: PileRef) -> Option<&[Card]> {
        match pile {
            PileRef::Tableau(i) => self.columns.get(usize::from(i)).map(Vec::as_slice),
            PileRef::Stock
            | PileRef::Waste
            | PileRef::Foundation(_)
            | PileRef::Cell(_)
            | PileRef::Pyramid { .. } => None,
        }
    }

    /// Cards of `pile` that may leave it: the top card of the waste or reserve, or the cards of a
    /// tableau column. The stock moves only through [`Move::Stock`] and foundations do not give
    /// cards back.
    pub(super) fn movable(&self, pile: PileRef) -> Result<&[Card], MoveError> {
        match pile {
            PileRef::Waste => Ok(self.talon.waste_top()),
            PileRef::Cell(0) => Ok(self.reserve.top()),
            PileRef::Tableau(i) => self
                .columns
                .get(usize::from(i))
                .map(Vec::as_slice)
                .ok_or(MoveError::NoSuchPile(pile)),
            PileRef::Stock | PileRef::Foundation(_) => Err(MoveError::Unsupported),
            PileRef::Cell(_) | PileRef::Pyramid { .. } => Err(MoveError::NoSuchPile(pile)),
        }
    }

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
        self.accepts(from, to, run)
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
            PileRef::Tableau(_) => self.accepts_tableau(from, to, run, first),
            PileRef::Stock | PileRef::Waste | PileRef::Cell(_) | PileRef::Pyramid { .. } => {
                Err(MoveError::TargetRejects)
            }
        }
    }

    fn accepts_foundation(&self, index: u8, first: Card, count: usize) -> Result<(), MoveError> {
        if count != 1 {
            return Err(MoveError::CountOutOfRange {
                count: u8::try_from(count).unwrap_or(u8::MAX),
            });
        }
        self.foundations
            .accepts(usize::from(index), first)
            .then_some(())
            .ok_or(MoveError::TargetRejects)
    }

    fn accepts_tableau(
        &self,
        from: PileRef,
        to: PileRef,
        run: &[Card],
        first: Card,
    ) -> Result<(), MoveError> {
        if let PileRef::Tableau(_) = from {
            let whole = self.column(from).is_some_and(|col| col.len() == run.len());
            if (!self.partial_move && !whole) || !rules::descending_alternating_wrap(run) {
                return Err(MoveError::InvalidSequence);
            }
        }
        let fits = self.column(to).is_some_and(|column| match column.last() {
            Some(&top) => rules::fits_alternating_wrap(top, first),
            None => true,
        });
        fits.then_some(()).ok_or(MoveError::TargetRejects)
    }

    fn open_mut(&mut self, pile: PileRef) -> Option<&mut Vec<Card>> {
        match pile {
            PileRef::Waste => Some(self.talon.waste_mut()),
            PileRef::Cell(0) => Some(self.reserve.cards_mut()),
            PileRef::Foundation(i) => self.foundations.pile_mut(usize::from(i)),
            PileRef::Tableau(i) => self.columns.get_mut(usize::from(i)),
            PileRef::Stock | PileRef::Cell(_) | PileRef::Pyramid { .. } => None,
        }
    }

    fn transfer(&mut self, from: PileRef, to: PileRef, count: u8) -> Result<(), MoveError> {
        self.check_transfer(from, to, count)?;
        split_transfer(self, from, to, count, Self::open_mut);
        if let PileRef::Tableau(i) = from
            && let Some(column) = self.columns.get_mut(usize::from(i))
            && column.is_empty()
            && let Some(card) = self.reserve.pop()
        {
            column.push(card);
        }
        Ok(())
    }
}
