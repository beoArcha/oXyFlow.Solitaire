use super::Talon;
use crate::solver_models::face::Face;
use crate::solver_models::hash::PositionHash;

impl<const CARDS: usize> Talon<CARDS> {
    /// One stock move: `count` cards to the waste, or the whole waste back to the stock when the
    /// stock is empty and recycles remain. Returns `false` when neither drawing nor redealing is possible.
    pub(in crate::solver_models) fn draw_redeal(&mut self, count: usize) -> bool {
        let stock = usize::from(self.stock_len);
        if stock == 0 {
            let waste = usize::from(self.waste_len);
            if waste == 0 || !self.take_recycle() {
                return false;
            }
            for i in 0..waste {
                self.stock[i] = self.waste[waste - 1 - i];
            }
            self.stock_len = self.waste_len;
            self.waste_len = 0;
            return true;
        }
        for _ in 0..count.min(stock) {
            self.draw();
        }
        true
    }

    fn take_recycle(&mut self) -> bool {
        match &mut self.recycles_left {
            None => true,
            Some(0) => false,
            Some(left) => {
                *left -= 1;
                true
            }
        }
    }

    /// The cards in the order they are drawn from the start of a pass, and how many of them are in
    /// the waste. Plays take cards out of this order and never change it.
    pub(in crate::solver_models) fn in_order(&self) -> (impl Iterator<Item = Face> + '_, usize) {
        let waste = self.waste().iter();
        let stock = self.stock().iter().rev();
        (waste.chain(stock).copied(), usize::from(self.waste_len))
    }

    /// The talon whose [`Talon::in_order`] is `cards` with the first `drawn` of them in the waste.
    pub(in crate::solver_models) fn from_order(cards: &[Face], drawn: usize) -> Option<Self> {
        const { assert!(CARDS <= u8::MAX as usize) };
        if cards.len() > CARDS {
            return None;
        }
        let (waste, stock) = cards.split_at_checked(drawn)?;
        let mut talon = Self::empty();
        talon.waste[..drawn].copy_from_slice(waste);
        talon.waste_len = u8::try_from(drawn).ok()?;
        talon.stock[..stock.len()].copy_from_slice(stock);
        talon.stock[..stock.len()].reverse();
        talon.stock_len = u8::try_from(stock.len()).ok()?;
        Some(talon)
    }

    /// Feeds the exact order of stock and waste when passes repeat and cards stay in order.
    pub(in crate::solver_models) fn feed_ordered(&self, hash: &mut PositionHash) {
        hash.feed_bytes(self.stock());
        hash.feed_bytes(self.waste());
    }

    /// Feeds the cards as one set when draw-1 makes every remaining card reachable without
    /// reordering.
    pub(in crate::solver_models) fn feed_set(&self, hash: &mut PositionHash) {
        let set = self
            .stock()
            .iter()
            .chain(self.waste())
            .fold(0, |set, card| set | 1_u64 << card);
        hash.feed(set);
    }
}
