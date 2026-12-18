//! Move generation and the hint of Scorpion.

use super::Scorpion;
use crate::games::{ends_with_complete_run, index_ref, ranked_hints, transfers_from};
use crate::moves::Move;
use crate::pile::PileRef;
use crate::rules;

type HintRule = fn(&Scorpion, PileRef, PileRef, u8) -> bool;

/// Hint priorities, best first. Only transfers are ranked; the stock deal is the fallback.
const HINT_RULES: [HintRule; 4] = [
    Scorpion::completes_run,
    Scorpion::reveals_card,
    Scorpion::builds_on_suit,
    Scorpion::splits_to_empty,
];

impl Scorpion {
    fn columns(&self) -> impl Iterator<Item = PileRef> {
        (0..self.columns.len()).map(|i| PileRef::Tableau(index_ref(i)))
    }

    fn cells(&self) -> impl Iterator<Item = PileRef> {
        (0..self.reserves.len()).map(|i| PileRef::Cell(index_ref(i)))
    }

    /// Every move [`Scorpion::execute`] accepts: the stock deal when the stock has cards, then each
    /// valid transfer of a reserve card or a group onto any tableau column.
    pub(super) fn enumerate_moves(&self) -> Vec<Move> {
        let stock = (self.rules.has_stock() && !self.stock.is_empty()).then_some(Move::Stock);
        let sources = self.cells().chain(self.columns());
        stock
            .into_iter()
            .chain(sources.flat_map(|from| {
                let available = self.movable(from).map_or(0, <[_]>::len);
                transfers_from(
                    from,
                    available,
                    || self.columns(),
                    |to, count| self.check_transfer(from, to, count).is_ok(),
                )
            }))
            .collect()
    }

    /// The hint candidates, best first: completing a king-to-ace run, uncovering a face-down card,
    /// building down in suit when the moved group does not already fit where it lies, splitting a
    /// partial group into an empty column, and last the stock deal.
    pub(super) fn suggestions(&self) -> Vec<Move> {
        let moves = self.enumerate_moves();
        let mut ranked = ranked_hints(self, &moves, &HINT_RULES);
        if moves.contains(&Move::Stock) {
            ranked.push(Move::Stock);
        }
        ranked
    }

    fn moves_all_face_up(&self, from: PileRef, count: u8) -> bool {
        self.column(from)
            .is_some_and(|column| column.up.len() == usize::from(count))
    }

    fn rests_on_fit(&self, from: PileRef, count: u8) -> bool {
        let Some(column) = self.column(from) else {
            return false;
        };
        let at = column.up.len().saturating_sub(usize::from(count));
        let below = at.checked_sub(1).and_then(|index| column.up.get(index));
        let bottom = column.up.get(at);
        below
            .zip(bottom)
            .is_some_and(|(&below, &bottom)| rules::fits_same_suit(below, bottom))
    }

    fn is_whole_column(&self, from: PileRef, count: u8) -> bool {
        let no_face_down = self
            .column(from)
            .is_some_and(|column| column.down.is_empty());
        no_face_down && self.moves_all_face_up(from, count)
    }

    fn completes_run(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        let (Ok(cards), Some(target)) = (self.movable(from), self.column(to)) else {
            return false;
        };
        let Some(start) = cards.len().checked_sub(usize::from(count)) else {
            return false;
        };
        let mut combined = target.up.clone();
        combined.extend_from_slice(&cards[start..]);
        ends_with_complete_run(&combined)
    }

    fn reveals_card(&self, from: PileRef, _to: PileRef, count: u8) -> bool {
        let hides_card = self
            .column(from)
            .is_some_and(|column| !column.down.is_empty());
        hides_card && self.moves_all_face_up(from, count)
    }

    fn builds_on_suit(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        let Some(target) = self.column(to) else {
            return false;
        };
        !target.up.is_empty() && !self.rests_on_fit(from, count)
    }

    fn splits_to_empty(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        let Some(target) = self.column(to) else {
            return false;
        };
        target.up.is_empty()
            && !self.is_whole_column(from, count)
            && !self.rests_on_fit(from, count)
    }
}
