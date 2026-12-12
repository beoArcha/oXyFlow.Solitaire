//! Validation and execution of Yukon moves, including the automatic flip of a face-down card.
//! Which card fits onto a column comes from the rule set's [`crate::rules::BuildRule`].

use super::{COLUMNS, Column, FOUNDATIONS, Yukon};
use crate::card::{Card, Rank};
use crate::games::{check_pile_transfer, split_transfer};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::rules;

fn top_card(cards: &[Card]) -> &[Card] {
    cards
        .get(cards.len().saturating_sub(1)..)
        .unwrap_or_default()
}

impl Yukon {
    pub(super) fn execute(&mut self, mv: Move) -> Result<(), MoveError> {
        match mv {
            Move::Transfer { from, to, count } => self.transfer(from, to, count),
            Move::Stock if self.rules.has_stock() => self.draw(),
            Move::Stock | Move::Remove { .. } => Err(MoveError::Unsupported),
        }
    }

    /// Turns the top stock card onto the waste. The waste is never turned back: one pass only.
    fn draw(&mut self) -> Result<(), MoveError> {
        let card = self.stock.pop().ok_or(MoveError::StockEmpty)?;
        self.waste.push(card);
        Ok(())
    }

    fn exists(&self, pile: PileRef) -> bool {
        match pile {
            PileRef::Waste => self.rules.has_stock(),
            PileRef::Foundation(i) => usize::from(i) < FOUNDATIONS,
            PileRef::Tableau(i) => usize::from(i) < COLUMNS,
            PileRef::Stock | PileRef::Cell(_) | PileRef::Pyramid { .. } => false,
        }
    }

    pub(super) fn column(&self, pile: PileRef) -> Option<&Column> {
        match pile {
            PileRef::Tableau(i) => self.columns.get(usize::from(i)),
            _ => None,
        }
    }

    /// The cards of `pile` that may leave it: every face-up card of a column (a group moves with
    /// all the cards above its bottom card), the top card of the waste or of a foundation.
    pub(super) fn movable(&self, pile: PileRef) -> Result<&[Card], MoveError> {
        match pile {
            PileRef::Waste if self.rules.has_stock() => Ok(top_card(&self.waste)),
            PileRef::Foundation(i) => self
                .foundations
                .get(usize::from(i))
                .map(|cards| top_card(cards))
                .ok_or(MoveError::NoSuchPile(pile)),
            PileRef::Tableau(_) => self
                .column(pile)
                .map(|column| column.up.as_slice())
                .ok_or(MoveError::NoSuchPile(pile)),
            _ => Err(MoveError::NoSuchPile(pile)),
        }
    }

    /// Why the top `count` cards of `from` cannot go onto `to`, or `Ok` when the move is legal.
    ///
    /// Errors, in order: a missing pile is `NoSuchPile`; an empty source is `EmptySource`; a count
    /// of 0 or above the face-up cards is `CountOutOfRange`, and so is more than one card for a
    /// foundation; every other refusal is `TargetRejects`.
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
        self.accepts(from, to, group)
    }

    fn accepts(&self, from: PileRef, to: PileRef, group: &[Card]) -> Result<(), MoveError> {
        let [bottom, ..] = *group else {
            return Err(MoveError::TargetRejects);
        };
        if to == from {
            return Err(MoveError::TargetRejects);
        }
        match to {
            PileRef::Foundation(i) => self.accepts_foundation(from, i, bottom, group.len()),
            PileRef::Tableau(_) => self.accepts_tableau(to, bottom),
            _ => Err(MoveError::TargetRejects),
        }
    }

    fn accepts_foundation(
        &self,
        from: PileRef,
        index: u8,
        bottom: Card,
        count: usize,
    ) -> Result<(), MoveError> {
        if count != 1 {
            return Err(MoveError::CountOutOfRange {
                count: u8::try_from(count).unwrap_or(u8::MAX),
            });
        }
        let pile = self.foundations.get(usize::from(index)).map(Vec::as_slice);
        let fits = !matches!(from, PileRef::Foundation(_))
            && pile.is_some_and(|pile| rules::builds_foundation_up(pile, bottom));
        fits.then_some(()).ok_or(MoveError::TargetRejects)
    }

    fn accepts_tableau(&self, to: PileRef, bottom: Card) -> Result<(), MoveError> {
        let fits = self
            .column(to)
            .is_some_and(|column| match column.up.last() {
                Some(&top) => self.rules.build().fits(top, bottom),
                None => bottom.rank == Rank::King,
            });
        fits.then_some(()).ok_or(MoveError::TargetRejects)
    }

    fn open_mut(&mut self, pile: PileRef) -> Option<&mut Vec<Card>> {
        match pile {
            PileRef::Waste => Some(&mut self.waste),
            PileRef::Foundation(i) => self.foundations.get_mut(usize::from(i)),
            PileRef::Tableau(i) => self.columns.get_mut(usize::from(i)).map(|c| &mut c.up),
            _ => None,
        }
    }

    fn transfer(&mut self, from: PileRef, to: PileRef, count: u8) -> Result<(), MoveError> {
        self.check_transfer(from, to, count)?;
        split_transfer(self, from, to, count, Self::open_mut);
        self.flip_exposed(from);
        Ok(())
    }

    fn flip_exposed(&mut self, pile: PileRef) {
        let PileRef::Tableau(i) = pile else {
            return;
        };
        let Some(column) = self.columns.get_mut(usize::from(i)) else {
            return;
        };
        if column.up.is_empty() {
            column.up.extend(column.down.pop());
        }
    }
}
