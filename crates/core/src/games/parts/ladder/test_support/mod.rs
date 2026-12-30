//! What the tests of the games need to lay out a table by hand.

use super::{Ladder, LadderRules};
use crate::card::Card;

impl<R: LadderRules> Ladder<R> {
    /// A table without cards.
    pub(crate) fn cleared(rules: R) -> Self {
        Self::with_stock(rules, Default::default(), Vec::new())
    }

    pub(crate) fn stock_mut(&mut self) -> &mut Vec<Card> {
        self.talon.as_mut().unwrap().stock_mut()
    }

    pub(crate) fn waste_mut(&mut self) -> &mut Vec<Card> {
        self.talon.as_mut().unwrap().waste_mut()
    }

    pub(crate) fn foundation_mut(&mut self, index: usize) -> &mut Vec<Card> {
        self.foundations.pile_mut(index).unwrap()
    }

    pub(crate) fn set_recycles(&mut self, recycles: u32) {
        self.talon.as_mut().unwrap().set_recycles(recycles);
    }
}
