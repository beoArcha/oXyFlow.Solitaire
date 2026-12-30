//! The hint of Yukon: a card to a foundation, then a group that uncovers a face-down card, then a
//! group that leaves a card it did not fit on, or empties a column, then the waste onto a column.
//! Never a group that already rests on a card it fits, so following the hints cannot move a group
//! back and forth.

use super::Yukon;
use crate::games::HintRule;
use crate::pile::PileRef;

pub(super) const RULES: [HintRule<Yukon>; 4] = [
    Yukon::to_foundation,
    Yukon::reveals_card,
    Yukon::improves_column,
    Yukon::waste_to_column,
];

impl Yukon {
    fn reveals_card(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        self.column(to).is_some() && self.uncovers_card(from, count)
    }

    /// Whether the group of the top `count` cards of `from` lies on a face-up card it fits.
    fn rests_on_fit(&self, from: PileRef, count: u8) -> bool {
        let Some(column) = self.column(from) else {
            return false;
        };
        let at = column.up.len().saturating_sub(usize::from(count));
        let below = at.checked_sub(1).and_then(|index| column.up.get(index));
        let bottom = column.up.get(at);
        below
            .zip(bottom)
            .is_some_and(|(&below, &bottom)| self.rules.build().fits(below, bottom))
    }

    fn improves_column(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        let Some(target) = self.column(to) else {
            return false;
        };
        let whole_column = self.moves_all_face_up(from, count) && !self.uncovers_card(from, count);
        let pointless = target.up.is_empty() && whole_column;
        self.column(from).is_some() && !pointless && !self.rests_on_fit(from, count)
    }
}
