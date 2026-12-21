//! Validation and execution of Scorpion moves, including the automatic flip of an exposed
//! face-down card, the one-time stock deal, and automatic collection of complete runs.

use super::{Column, FOUNDATIONS, STOCK_DEAL, Scorpion};
use crate::card::{Card, Rank};
use crate::games::{check_pile_transfer, collect_complete_run, flip_exposed, split_transfer};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::rules::{self, EmptyColumn};

impl Scorpion {
    pub(super) fn execute(&mut self, mv: Move) -> Result<(), MoveError> {
        match mv {
            Move::Transfer { from, to, count } => self.transfer(from, to, count),
            Move::Stock if self.rules.has_stock() => self.deal_stock(),
            Move::Stock | Move::Redeal | Move::Remove { .. } | Move::Extract { .. } => {
                Err(MoveError::Unsupported)
            }
        }
    }

    fn deal_stock(&mut self) -> Result<(), MoveError> {
        if self.stock.is_empty() {
            return Err(MoveError::StockEmpty);
        }
        let deal_count = usize::from(STOCK_DEAL).min(self.columns.len());
        for column in self.columns.iter_mut().take(deal_count) {
            column.up.extend(self.stock.pop());
        }
        for index in 0..deal_count {
            self.collect_run(index);
        }
        Ok(())
    }

    fn exists(&self, pile: PileRef) -> bool {
        match pile {
            PileRef::Stock => self.rules.has_stock(),
            PileRef::Cell(i) => usize::from(i) < self.reserves.len(),
            PileRef::Foundation(i) => usize::from(i) < FOUNDATIONS,
            PileRef::Tableau(i) => usize::from(i) < self.columns.len(),
            PileRef::Waste | PileRef::Pyramid { .. } => false,
        }
    }

    pub(super) fn column(&self, pile: PileRef) -> Option<&Column> {
        match pile {
            PileRef::Tableau(i) => self.columns.get(usize::from(i)),
            _ => None,
        }
    }

    /// The cards of `pile` that may leave it: every face-up card of a column or a reserve card.
    ///
    /// Errors: a missing pile is `NoSuchPile`; the stock and the foundations never give cards away,
    /// so they are `Unsupported`.
    pub(super) fn movable(&self, pile: PileRef) -> Result<&[Card], MoveError> {
        match pile {
            PileRef::Tableau(_) => self
                .column(pile)
                .map(|column| column.up.as_slice())
                .ok_or(MoveError::NoSuchPile(pile)),
            PileRef::Cell(i) => self
                .reserves
                .get(usize::from(i))
                .map(Vec::as_slice)
                .ok_or(MoveError::NoSuchPile(pile)),
            PileRef::Stock if self.rules.has_stock() => Err(MoveError::Unsupported),
            PileRef::Foundation(i) if usize::from(i) < FOUNDATIONS => Err(MoveError::Unsupported),
            _ => Err(MoveError::NoSuchPile(pile)),
        }
    }

    /// Why the top `count` cards of `from` cannot go onto `to`, or `Ok` when the move is legal.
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
            PileRef::Tableau(_) => self.accepts_tableau(to, bottom),
            _ => Err(MoveError::TargetRejects),
        }
    }

    fn accepts_tableau(&self, to: PileRef, bottom: Card) -> Result<(), MoveError> {
        let fits = self
            .column(to)
            .is_some_and(|column| match column.up.last() {
                Some(&top) => rules::fits_same_suit(top, bottom),
                None => match self.rules.empty_column() {
                    EmptyColumn::KingOnly => bottom.rank == Rank::King,
                    EmptyColumn::Any => true,
                },
            });
        fits.then_some(()).ok_or(MoveError::TargetRejects)
    }

    fn open_mut(&mut self, pile: PileRef) -> Option<&mut Vec<Card>> {
        match pile {
            PileRef::Cell(i) => self.reserves.get_mut(usize::from(i)),
            PileRef::Tableau(i) => self.columns.get_mut(usize::from(i)).map(|c| &mut c.up),
            _ => None,
        }
    }

    fn transfer(&mut self, from: PileRef, to: PileRef, count: u8) -> Result<(), MoveError> {
        self.check_transfer(from, to, count)?;
        split_transfer(self, from, to, count, Self::open_mut);
        if let PileRef::Tableau(source) = from {
            self.flip_exposed(usize::from(source));
        }
        if let PileRef::Tableau(target) = to {
            self.collect_run(usize::from(target));
        }
        Ok(())
    }

    fn flip_exposed(&mut self, index: usize) {
        if let Some(column) = self.columns.get_mut(index) {
            flip_exposed(&mut column.down, &mut column.up);
        }
    }

    fn collect_run(&mut self, index: usize) {
        if let Some(column) = self.columns.get_mut(index) {
            collect_complete_run(&mut column.down, &mut column.up, &mut self.foundations);
        }
    }
}
