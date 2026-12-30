//! Validation and execution of transfers, including the automatic flip of a face-down card.

use super::{Ladder, LadderRules, Talon};
use crate::card::Card;
use crate::games::{check_pile_transfer, split_transfer, top_card};
use crate::moves::MoveError;
use crate::pile::PileRef;

impl<R: LadderRules> Ladder<R> {
    /// The cards of `pile` that may leave it: every face-up card of a column, the top card of the
    /// waste or of a foundation. The stock gives its cards only through
    /// [`crate::moves::Move::Stock`].
    pub(super) fn movable(&self, pile: PileRef) -> Result<&[Card], MoveError> {
        let cards = match pile {
            PileRef::Stock if self.talon.is_some() => return Err(MoveError::Unsupported),
            PileRef::Waste => self.talon.as_ref().map(Talon::waste_top),
            PileRef::Foundation(index) => self.foundations.pile(usize::from(index)).map(top_card),
            PileRef::Tableau(_) => self.column(pile).map(|column| column.up.as_slice()),
            PileRef::Stock | PileRef::Cell(_) | PileRef::Pyramid { .. } => None,
        };
        cards.ok_or(MoveError::NoSuchPile(pile))
    }

    fn exists(&self, pile: PileRef) -> bool {
        !matches!(self.movable(pile), Err(MoveError::NoSuchPile(_)))
    }

    /// Why the top `count` cards of `from` cannot go onto `to`, or `Ok` when the move is legal.
    ///
    /// Errors, in order: a missing pile is `NoSuchPile`; the stock as a source is `Unsupported`;
    /// an empty source is `EmptySource`; a count of 0, above the movable cards, or above 1 for a
    /// foundation target is `CountOutOfRange`; every other refusal is `TargetRejects`.
    pub(super) fn check_transfer(
        &self,
        from: PileRef,
        to: PileRef,
        count: u8,
    ) -> Result<(), MoveError> {
        let group = check_pile_transfer(
            from,
            to,
            count,
            |pile| self.exists(pile),
            |pile| self.movable(pile),
        )?;
        if to.is_foundation() && to != from && count != 1 {
            return Err(MoveError::CountOutOfRange { count });
        }
        let lowest = group.first().filter(|_| to != from);
        let fits = lowest.is_some_and(|&card| self.takes(from, to, card));
        fits.then_some(()).ok_or(MoveError::TargetRejects)
    }

    fn takes(&self, from: PileRef, to: PileRef, card: Card) -> bool {
        match to {
            PileRef::Foundation(index) => {
                !from.is_foundation() && self.foundations.accepts(usize::from(index), card)
            }
            PileRef::Tableau(_) => {
                let column = self.column(to);
                column.is_some_and(|column| self.rules.builds_on(column, card))
            }
            _ => false,
        }
    }

    fn open_mut(&mut self, pile: PileRef) -> Option<&mut Vec<Card>> {
        match pile {
            PileRef::Waste => self.talon.as_mut().map(Talon::waste_mut),
            PileRef::Foundation(i) => self.foundations.pile_mut(usize::from(i)),
            PileRef::Tableau(i) => self.columns.get_mut(usize::from(i)).map(|c| &mut c.up),
            _ => None,
        }
    }

    pub(super) fn transfer(
        &mut self,
        from: PileRef,
        to: PileRef,
        count: u8,
    ) -> Result<(), MoveError> {
        self.check_transfer(from, to, count)?;
        split_transfer(self, from, to, count, Self::open_mut);
        if let PileRef::Tableau(index) = from
            && let Some(column) = self.columns.get_mut(usize::from(index))
        {
            column.turn_exposed();
        }
        Ok(())
    }
}
