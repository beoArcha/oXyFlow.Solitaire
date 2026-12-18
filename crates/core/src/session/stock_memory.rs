//! Bounded memory of stock cards the player has already seen, together with each card's current
//! position in the stock pile (when still there) so draw-3 keeps triple phase.

use crate::card::{Card, CardId};
use crate::game::{HintKnowledge, StockKind, Variant};
use crate::pile::{PileRef, PileSnapshot, TableCard};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct StockEntry {
    pub(super) card: Card,
    pub(super) stock_index: Option<usize>,
}

/// Last `N` stock cards the player has seen and still present in the talon, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StockMemory {
    limit: usize,
    entries: Vec<StockEntry>,
}

impl StockMemory {
    pub(super) fn limit_for(variant: Variant, knowledge: HintKnowledge) -> usize {
        if variant.rules().facts().stock != StockKind::DrawToWaste {
            return 0;
        }
        let HintKnowledge::Player { stock_memory } = knowledge else {
            return 0;
        };
        usize::from(stock_memory)
    }

    pub(super) fn initial(limit: usize, piles: &[PileSnapshot]) -> Self {
        let mut memory = Self {
            limit,
            entries: Vec::new(),
        };
        if limit > 0 {
            memory.record_face_up_stock(pile_cards(piles, PileRef::Stock));
        }
        memory
    }

    pub(super) fn knows_stock_slot(&self, index: usize) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.stock_index == Some(index))
    }

    pub(super) fn stock_card(&self, index: usize) -> Option<Card> {
        self.entries
            .iter()
            .find(|entry| entry.stock_index == Some(index))
            .map(|entry| entry.card)
    }

    pub(super) fn stock_slots(&self) -> impl Iterator<Item = (usize, Card)> + '_ {
        self.entries
            .iter()
            .filter_map(|entry| entry.stock_index.map(|index| (index, entry.card)))
    }

    pub(super) fn after_move(
        &self,
        before: Option<&[PileSnapshot]>,
        after: &[PileSnapshot],
    ) -> Self {
        let mut next = self.clone();
        if let Some(before) = before {
            next.observe(before, after);
        }
        next
    }

    pub(super) fn observe(&mut self, before: &[PileSnapshot], after: &[PileSnapshot]) {
        if self.limit == 0 {
            return;
        }
        let stock_before = pile_cards(before, PileRef::Stock);
        let stock_after = pile_cards(after, PileRef::Stock);
        let waste_before = pile_cards(before, PileRef::Waste);
        let waste_after = pile_cards(after, PileRef::Waste);
        if is_recycle(stock_before, stock_after, waste_before, waste_after) {
            self.observe_recycle(waste_before, stock_after);
            return;
        }
        self.drop_left_waste(waste_before, waste_after);
        self.drop_drawn_stock(stock_after.len());
        self.record_new_waste(waste_before.len(), waste_after);
        if stock_after.len() != stock_before.len() {
            self.record_face_up_stock(stock_after);
        }
    }

    fn observe_recycle(&mut self, waste_before: &[TableCard], stock_after: &[TableCard]) {
        let len = waste_before.len();
        self.entries.iter_mut().for_each(|entry| {
            let pos = waste_before
                .iter()
                .position(|tc| tc.card.id == entry.card.id);
            entry.stock_index = pos.map(|index| len - 1 - index);
        });
        self.record_face_up_stock(stock_after);
    }

    fn drop_left_waste(&mut self, waste_before: &[TableCard], waste_after: &[TableCard]) {
        let left = |id: CardId| {
            waste_before.iter().any(|tc| tc.card.id == id)
                && !waste_after.iter().any(|after| after.card.id == id)
        };
        self.entries.retain(|entry| !left(entry.card.id));
    }

    fn drop_drawn_stock(&mut self, stock_len: usize) {
        self.entries
            .retain(|entry| entry.stock_index.is_none_or(|index| index < stock_len));
    }

    fn record_new_waste(&mut self, prev_len: usize, waste_after: &[TableCard]) {
        let drawn = waste_after
            .get(prev_len..)
            .unwrap_or_default()
            .iter()
            .filter(|tc| tc.face_up);
        for tc in drawn {
            self.push_seen(tc.card, None);
        }
    }

    fn record_face_up_stock(&mut self, stock: &[TableCard]) {
        for (index, tc) in stock.iter().enumerate().filter(|(_, tc)| tc.face_up) {
            self.push_seen(tc.card, Some(index));
        }
    }

    fn push_seen(&mut self, card: Card, stock_index: Option<usize>) {
        if self.limit == 0 {
            return;
        }
        self.entries.retain(|entry| entry.card.id != card.id);
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(StockEntry { card, stock_index });
    }
}

fn pile_cards(piles: &[PileSnapshot], target: PileRef) -> &[TableCard] {
    piles
        .iter()
        .find(|snapshot| snapshot.pile == target)
        .map_or(&[], |snapshot| snapshot.cards.as_slice())
}

fn is_recycle(
    stock_before: &[TableCard],
    stock_after: &[TableCard],
    waste_before: &[TableCard],
    waste_after: &[TableCard],
) -> bool {
    stock_before.is_empty()
        && !waste_before.is_empty()
        && waste_after.is_empty()
        && stock_after.len() == waste_before.len()
}
