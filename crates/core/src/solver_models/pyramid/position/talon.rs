use super::Position;
use crate::solver_models::pyramid::position::Slot;

impl Position {
    #[inline]
    pub(in crate::solver_models::pyramid) fn talon_len(&self) -> u8 {
        self.talon_mask.count_ones() as u8
    }

    #[inline]
    pub(in crate::solver_models::pyramid) fn stock_len(&self) -> u8 {
        self.talon_len().saturating_sub(self.waste_len)
    }

    /// Bit indices of `(stock_top, waste_top)` in `talon_values`, found in one pass over
    /// `talon_mask`.
    #[inline]
    pub(in crate::solver_models::pyramid) fn talon_tops(&self) -> (Option<usize>, Option<usize>) {
        let mut remaining = self.talon_mask;
        if self.waste_len == 0 {
            let stock = (remaining != 0).then_some(remaining.trailing_zeros() as usize);
            return (stock, None);
        }
        for _ in 0..(self.waste_len - 1) {
            remaining &= remaining.wrapping_sub(1);
        }
        let waste = (remaining != 0).then_some(remaining.trailing_zeros() as usize);
        remaining &= remaining.wrapping_sub(1);
        let stock = (remaining != 0).then_some(remaining.trailing_zeros() as usize);
        (stock, waste)
    }

    pub(in crate::solver_models::pyramid) fn talon_values(&self) -> impl Iterator<Item = u8> + '_ {
        let mut remaining = self.talon_mask;
        std::iter::from_fn(move || {
            if remaining == 0 {
                return None;
            }
            let bit = remaining.trailing_zeros() as usize;
            remaining &= remaining - 1;
            Some(self.talon_values[bit])
        })
    }

    #[inline]
    pub(in crate::solver_models::pyramid) fn talon_value(&self, bit: usize) -> u8 {
        self.talon_values[bit]
    }

    pub(in crate::solver_models::pyramid) fn can_draw(&self) -> bool {
        self.stock_len() > 0 || (self.waste_len > 0 && self.recycles_left > 0)
    }

    /// One `Move::Stock`: the stock top to the waste, or the waste back to the stock.
    pub(in crate::solver_models::pyramid) fn draw(&mut self) {
        if self.stock_len() > 0 {
            self.waste_len += 1;
            return;
        }
        if self.waste_len > 0 && self.recycles_left > 0 {
            self.waste_len = 0;
            self.recycles_left -= 1;
        }
    }

    pub(in crate::solver_models::pyramid) fn take(&mut self, slot: Slot) {
        match slot {
            Slot::Stock => {
                if let (Some(bit), _) = self.talon_tops() {
                    self.talon_mask &= !(1 << bit);
                }
            }
            Slot::Waste => {
                if let (_, Some(bit)) = self.talon_tops() {
                    self.talon_mask &= !(1 << bit);
                    self.waste_len = self.waste_len.saturating_sub(1);
                }
            }
            Slot::Pyramid(at) => self.mask &= !(1 << at),
        }
    }
}
