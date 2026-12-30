//! Hint rules that more than one game on this table ranks, and the questions they are made of.

use super::{Column, Ladder, LadderRules};
use crate::pile::PileRef;

impl<R: LadderRules> Ladder<R> {
    pub(crate) fn to_foundation(&self, from: PileRef, to: PileRef, _count: u8) -> bool {
        !from.is_foundation() && to.is_foundation()
    }

    pub(crate) fn waste_to_column(&self, from: PileRef, to: PileRef, _count: u8) -> bool {
        from == PileRef::Waste && self.column(to).is_some()
    }

    /// Whether `count` cards are all the face-up cards of the column `from`.
    pub(crate) fn moves_all_face_up(&self, from: PileRef, count: u8) -> bool {
        self.column(from)
            .is_some_and(|column| column.up.len() == usize::from(count))
    }

    /// Whether taking `count` cards from the column `from` turns over a face-down card.
    pub(crate) fn uncovers_card(&self, from: PileRef, count: u8) -> bool {
        self.moves_all_face_up(from, count) && self.column(from).is_some_and(Column::hides_card)
    }
}
