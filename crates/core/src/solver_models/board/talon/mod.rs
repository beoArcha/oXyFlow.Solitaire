mod redeal;

use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::face::{self, Face, NONE, fill};
use crate::solver_models::hash::PositionHash;

/// A stock of at most `CARDS` cards and its waste, both with the top last.
#[derive(Clone)]
pub(in crate::solver_models) struct Talon<const CARDS: usize> {
    stock: [Face; CARDS],
    waste: [Face; CARDS],
    stock_len: u8,
    waste_len: u8,
    recycles_left: Option<u8>,
}

impl<const CARDS: usize> Talon<CARDS> {
    pub(in crate::solver_models) fn empty() -> Self {
        Self {
            stock: [NONE; CARDS],
            waste: [NONE; CARDS],
            stock_len: 0,
            waste_len: 0,
            recycles_left: None,
        }
    }

    /// `None` when the stock and the waste hold more than `CARDS` cards.
    pub(in crate::solver_models) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        const { assert!(CARDS <= u8::MAX as usize) };
        let mut talon = Self::empty();
        talon.stock_len = fill(&mut talon.stock, face::cards_of(piles, PileRef::Stock))?;
        talon.waste_len = fill(&mut talon.waste, face::cards_of(piles, PileRef::Waste))?;
        (usize::from(talon.stock_len) + usize::from(talon.waste_len) <= CARDS).then_some(talon)
    }

    pub(in crate::solver_models) fn is_empty(&self) -> bool {
        self.stock_len == 0 && self.waste_len == 0
    }

    pub(in crate::solver_models) fn waste_top(&self) -> Option<Face> {
        let top = self.waste_len.checked_sub(1)?;
        Some(self.waste[usize::from(top)])
    }

    /// The card that `draws` stock moves bring to the top of the waste, from the first draw on.
    pub(in crate::solver_models) fn drawn_by(&self, draws: u8) -> Option<Face> {
        let at = self.stock_len.checked_sub(draws)?;
        self.stock[..usize::from(self.stock_len)]
            .get(usize::from(at))
            .copied()
    }

    pub(in crate::solver_models) fn pop_waste(&mut self) {
        self.waste_len = self.waste_len.saturating_sub(1);
    }

    /// One [`Move::Stock`](crate::moves::Move::Stock): the top stock card to the waste, without
    /// redealing.
    pub(in crate::solver_models) fn draw(&mut self) {
        if let Some(card) = self.drawn_by(1) {
            self.waste[usize::from(self.waste_len)] = card;
            self.waste_len += 1;
            self.stock_len -= 1;
        }
    }

    pub(in crate::solver_models) fn stock(&self) -> &[Face] {
        &self.stock[..usize::from(self.stock_len)]
    }

    pub(in crate::solver_models) fn waste(&self) -> &[Face] {
        &self.waste[..usize::from(self.waste_len)]
    }

    pub(in crate::solver_models) fn set_stock_len(&mut self, len: u8) {
        self.stock_len = len;
    }

    pub(in crate::solver_models) fn clear_waste(&mut self) {
        self.waste_len = 0;
    }

    pub(in crate::solver_models) fn push_waste(&mut self, card: Face) -> Option<()> {
        let slot = self.waste.get_mut(usize::from(self.waste_len))?;
        *slot = card;
        self.waste_len += 1;
        Some(())
    }

    pub(in crate::solver_models) fn same(&self, other: &Self) -> bool {
        self.stock() == other.stock()
            && self.waste() == other.waste()
            && self.recycles_left == other.recycles_left
    }

    pub(in crate::solver_models) fn recycles_left(&self) -> Option<u8> {
        self.recycles_left
    }

    pub(in crate::solver_models) fn set_recycles_left(&mut self, recycles_left: Option<u8>) {
        self.recycles_left = recycles_left;
    }

    /// The length of the stock stands for its cards, because the rest of it never changes order.
    pub(in crate::solver_models) fn feed(&self, hash: &mut PositionHash) {
        hash.feed(u64::from(self.stock_len));
        hash.feed_bytes(self.waste());
    }
}
