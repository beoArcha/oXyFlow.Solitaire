//! Stock and waste talon: turns a fixed number of cards onto the waste and optionally recycles
//! the waste back into the stock without shuffling.

use crate::card::Card;
use crate::game::StockStatus;
use crate::games::{snapshot, top_card};
use crate::moves::MoveError;
use crate::pile::{PileRef, PileSnapshot};

/// Stock and waste piles with a draw size and an optional recycle cap (`None` for unlimited).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Talon {
    stock: Vec<Card>,
    waste: Vec<Card>,
    draw_size: usize,
    max_recycles: Option<u32>,
    recycles: u32,
}

impl Talon {
    /// Creates a talon with `stock` face down, an empty waste, `draw_size` cards turned per stock
    /// action (clamped to at least 1), and `max_recycles` allowed waste-to-stock turns.
    pub(crate) fn new(stock: Vec<Card>, draw_size: usize, max_recycles: Option<u32>) -> Self {
        Self {
            stock,
            waste: Vec::new(),
            draw_size: draw_size.max(1),
            max_recycles,
            recycles: 0,
        }
    }

    /// Cards currently in the stock, bottom to top.
    pub(crate) fn stock(&self) -> &[Card] {
        &self.stock
    }

    /// Cards currently in the waste, bottom to top.
    pub(crate) fn waste(&self) -> &[Card] {
        &self.waste
    }

    /// Playable top card of the waste as a one-card slice, or empty.
    pub(crate) fn waste_top(&self) -> &[Card] {
        top_card(&self.waste)
    }

    /// Mutable access to the waste pile for transfers out of it.
    pub(crate) fn waste_mut(&mut self) -> &mut Vec<Card> {
        &mut self.waste
    }

    #[cfg(test)]
    pub(crate) fn stock_mut(&mut self) -> &mut Vec<Card> {
        &mut self.stock
    }

    #[cfg(test)]
    pub(crate) fn set_recycles(&mut self, recycles: u32) {
        self.recycles = recycles;
    }

    /// Number of waste-to-stock recycles completed so far.
    pub(crate) fn recycles(&self) -> u32 {
        self.recycles
    }

    /// Recycles still allowed, or `None` when unlimited.
    pub(crate) fn recycles_left(&self) -> Option<u32> {
        self.max_recycles
            .map(|limit| limit.saturating_sub(self.recycles))
    }

    /// Whether the waste may still be turned back into the stock when the stock runs dry.
    pub(crate) fn recycle_allowed(&self) -> bool {
        self.recycles_left().is_none_or(|left| left > 0)
    }

    /// Whether [`Self::draw_or_recycle`] is currently legal.
    pub(crate) fn can_draw_or_recycle(&self) -> bool {
        !self.stock.is_empty() || (!self.waste.is_empty() && self.recycle_allowed())
    }

    /// Whether both stock and waste hold no cards.
    pub(crate) fn is_empty(&self) -> bool {
        self.stock.is_empty() && self.waste.is_empty()
    }

    /// Moves up to `draw_size` cards from the stock to the waste, or recycles the waste back into
    /// the stock in its original order when the stock is empty.
    pub(crate) fn draw_or_recycle(&mut self) -> Result<(), MoveError> {
        if self.stock.is_empty() {
            if self.waste.is_empty() {
                return Err(MoveError::StockEmpty);
            }
            if !self.recycle_allowed() {
                return Err(MoveError::PassesExhausted);
            }
            self.stock = std::mem::take(&mut self.waste);
            self.stock.reverse();
            self.recycles = self.recycles.saturating_add(1);
            return Ok(());
        }
        self.draw()
    }

    /// Moves up to `draw_size` cards from the stock to the waste. An empty stock is
    /// [`MoveError::StockEmpty`] even with cards in the waste, for a game that has only one pass
    /// and never speaks of the next.
    pub(crate) fn draw(&mut self) -> Result<(), MoveError> {
        if self.stock.is_empty() {
            return Err(MoveError::StockEmpty);
        }
        let from = self.stock.len().saturating_sub(self.draw_size);
        let mut drawn = self.stock.split_off(from);
        drawn.reverse();
        self.waste.extend(drawn);
        Ok(())
    }

    /// Read-only stock status counters for this talon.
    pub(crate) fn status(&self) -> StockStatus {
        StockStatus {
            recycles: self.recycles,
            recycles_left: self.recycles_left(),
            deals_left: None,
        }
    }

    /// Snapshots of the stock (face down) and waste (face up).
    pub(crate) fn snapshots(&self) -> [PileSnapshot; 2] {
        [
            snapshot(PileRef::Stock, &self.stock, &[]),
            snapshot(PileRef::Waste, &[], &self.waste),
        ]
    }
}
