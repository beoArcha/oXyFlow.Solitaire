use super::root::RootData;
use crate::solver_models::board::Unplaced;
use crate::solver_models::face::{Face, NONE};
use crate::solver_models::yukon::position::{Position, TALON_CAPACITY};

pub(super) fn collect_talon_order(position: &Position) -> Option<([Face; TALON_CAPACITY], usize)> {
    let mut talon_order = [NONE; TALON_CAPACITY];
    let mut talon_len = 0;
    let talon_cards = position
        .talon
        .waste()
        .iter()
        .chain(position.talon.stock().iter().rev());
    for &card in talon_cards {
        let slot = talon_order.get_mut(talon_len)?;
        *slot = card;
        talon_len += 1;
    }
    Some((talon_order, talon_len))
}

impl RootData {
    pub(super) fn encode_talon(&self, position: &Position) -> Option<(u64, u64)> {
        let stock = position.talon.stock();
        let root_stock = self.root.talon.stock();
        if stock.len() > root_stock.len() || stock != &root_stock[..stock.len()] {
            return None;
        }
        let drawn_limit = self.talon_len.checked_sub(stock.len())?;
        let mut waste_mask = 0_u64;
        let mut order = (0..drawn_limit).zip(&self.talon_order[..drawn_limit]);
        for &card in position.talon.waste() {
            let (at, _) = order.find(|&(_, &other)| other == card)?;
            waste_mask |= 1_u64 << at;
        }
        Some((waste_mask, u64::try_from(stock.len()).ok()?))
    }

    pub(super) fn decode_talon(
        &self,
        waste_mask: u64,
        stock_len: u64,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        let drawn_limit = self.take_stock(waste_mask, stock_len, position, unplaced)?;
        self.read_waste_cards(waste_mask, drawn_limit, position, unplaced)
    }

    fn take_stock(
        &self,
        waste_mask: u64,
        stock_len: u64,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<usize> {
        let stock_len = usize::try_from(stock_len)
            .ok()
            .filter(|&len| len <= self.root.talon.stock().len())?;
        let drawn_limit = self.talon_len.checked_sub(stock_len)?;
        let extra_waste = drawn_limit < u64::BITS as usize && (waste_mask >> drawn_limit) != 0;
        if extra_waste {
            return None;
        }
        position.talon.set_stock_len(u8::try_from(stock_len).ok()?);
        for &card in position.talon.stock() {
            unplaced.take(card)?;
        }
        Some(drawn_limit)
    }

    fn read_waste_cards(
        &self,
        waste_mask: u64,
        drawn_limit: usize,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        position.talon.clear_waste();
        for at in (0..drawn_limit).filter(|&at| (waste_mask >> at) & 1 == 1) {
            let card = unplaced.take(self.talon_order[at])?;
            position.talon.push_waste(card)?;
        }
        Some(())
    }
}
