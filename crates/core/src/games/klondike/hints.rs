//! The hint of Klondike: a foundation move, then a whole run onto a column, then the waste onto a
//! column, then a king that uncovers a face-down card. Never a king from the bottom of a column to
//! an empty column, or part of a run.

use super::Klondike;
use crate::card::Card;
use crate::games::HintRule;
use crate::games::parts::{Column, LadderRules};
use crate::pile::PileRef;

pub(super) const RULES: [HintRule<Klondike>; 4] = [
    Klondike::to_foundation,
    Klondike::run_onto_column,
    Klondike::waste_to_column,
    Klondike::king_reveals_card,
];

impl Klondike {
    fn run_onto_column(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        let occupied = self.column(to).is_some_and(|column| !column.up.is_empty());
        occupied && self.moves_all_face_up(from, count)
    }

    fn king_reveals_card(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        let empty = self.column(to).is_some_and(|column| column.up.is_empty());
        empty && self.uncovers_card(from, count)
    }

    /// Whether the stock may still bring a useful card: always in the first pass, when the player
    /// has not seen every card, and later only when a card of the stock or the waste has a place.
    pub(super) fn stock_is_useful(&self) -> bool {
        self.talon.as_ref().is_some_and(|talon| {
            let mut cards = talon.stock().iter().chain(talon.waste());
            talon.recycles() == 0 || cards.any(|&card| self.card_is_of_use(card))
        })
    }

    fn card_is_of_use(&self, card: Card) -> bool {
        self.foundations.any_accepts(card)
            || self.face_up_column_takes(card)
            || self.possible_empty_column_takes(card)
    }

    fn face_up_column_takes(&self, card: Card) -> bool {
        let build = self.rules.build();
        let mut face_up = self.columns.iter().flat_map(|column| &column.up);
        face_up.any(|&top| build.fits(top, card))
    }

    fn possible_empty_column_takes(&self, card: Card) -> bool {
        self.rules.starts_column(card) && !self.columns.iter().all(Column::hides_card)
    }
}
