//! Move generation and the hint of Yukon.

use super::{COLUMNS, FOUNDATIONS, Yukon, index_ref};
use crate::games::{ranked_hints, transfers_from};
use crate::moves::Move;
use crate::pile::PileRef;

type HintRule = fn(&Yukon, PileRef, PileRef, u8) -> bool;

/// Hint priorities, best first.
const HINT_RULES: [HintRule; 4] = [
    Yukon::to_foundation,
    Yukon::reveals_card,
    Yukon::improves_column,
    Yukon::waste_to_column,
];

fn columns() -> impl Iterator<Item = PileRef> {
    (0..COLUMNS).map(|i| PileRef::Tableau(index_ref(i)))
}

fn foundations() -> impl Iterator<Item = PileRef> {
    (0..FOUNDATIONS).map(|i| PileRef::Foundation(index_ref(i)))
}

impl Yukon {
    /// Every move [`Yukon::execute`] accepts: the stock turn, then each valid transfer of every
    /// count from the waste, every column and every foundation onto every foundation and column.
    pub(super) fn enumerate_moves(&self) -> Vec<Move> {
        let stock = (!self.stock.is_empty()).then_some(Move::Stock);
        let sources = std::iter::once(PileRef::Waste)
            .chain(columns())
            .chain(foundations());
        stock
            .into_iter()
            .chain(sources.flat_map(|from| {
                let available = self.movable(from).map_or(0, <[_]>::len);
                transfers_from(
                    from,
                    available,
                    || foundations().chain(columns()),
                    |to, count| self.check_transfer(from, to, count).is_ok(),
                )
            }))
            .collect()
    }

    /// The hint candidates, best first: a card to a foundation, then a group that uncovers a
    /// face-down card, then a group that leaves a card it did not fit on, or empties a column,
    /// then the waste onto a column, then a foundation take-back that enables a gain, and last the
    /// stock turn. Never a group that already rests on a card it fits, so following the hints
    /// cannot move a group back and forth.
    pub(super) fn suggestions(&self) -> Vec<Move> {
        let moves = self.enumerate_moves();
        let mut ranked = ranked_hints(self, &moves, &HINT_RULES);
        ranked.extend(self.useful_take_backs(&moves));
        if moves.contains(&Move::Stock) {
            ranked.push(Move::Stock);
        }
        ranked
    }

    fn useful_take_backs<'a>(&'a self, moves: &'a [Move]) -> impl Iterator<Item = Move> + 'a {
        moves
            .iter()
            .copied()
            .filter(|&mv| self.take_back_enables_gain(mv))
    }

    fn take_back_enables_gain(&self, mv: Move) -> bool {
        let Move::Transfer {
            from: PileRef::Foundation(_),
            to,
            count: 1,
        } = mv
        else {
            return false;
        };
        let mut next = self.clone();
        next.execute(mv).is_ok() && self.enables_gain_onto(&next, to)
    }

    fn enables_gain_onto(&self, next: &Self, to: PileRef) -> bool {
        self.waste_gains_onto(next, to)
            || columns().any(|from| from != to && self.column_gains_onto(next, from, to))
    }

    fn waste_gains_onto(&self, next: &Self, to: PileRef) -> bool {
        self.rules.has_stock()
            && next.check_transfer(PileRef::Waste, to, 1).is_ok()
            && self.check_transfer(PileRef::Waste, to, 1).is_err()
    }

    fn column_gains_onto(&self, next: &Self, from: PileRef, to: PileRef) -> bool {
        let Some(column) = self.column(from) else {
            return false;
        };
        let Some(count) = u8::try_from(column.up.len()).ok().filter(|&c| c > 0) else {
            return false;
        };
        next.check_transfer(from, to, count).is_ok()
            && self.check_transfer(from, to, count).is_err()
    }

    fn to_foundation(&self, from: PileRef, to: PileRef, _count: u8) -> bool {
        matches!(from, PileRef::Waste | PileRef::Tableau(_)) && matches!(to, PileRef::Foundation(_))
    }

    fn waste_to_column(&self, from: PileRef, to: PileRef, _count: u8) -> bool {
        from == PileRef::Waste && matches!(to, PileRef::Tableau(_))
    }

    fn moves_all_face_up(&self, from: PileRef, count: u8) -> bool {
        self.column(from)
            .is_some_and(|column| column.up.len() == usize::from(count))
    }

    fn reveals_card(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        let hides_card = self
            .column(from)
            .is_some_and(|column| !column.down.is_empty());
        self.column(to).is_some() && hides_card && self.moves_all_face_up(from, count)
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

    fn is_whole_column(&self, from: PileRef, count: u8) -> bool {
        let no_face_down = self
            .column(from)
            .is_some_and(|column| column.down.is_empty());
        no_face_down && self.moves_all_face_up(from, count)
    }

    fn improves_column(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        let Some(target) = self.column(to) else {
            return false;
        };
        let pointless = target.up.is_empty() && self.is_whole_column(from, count);
        self.column(from).is_some() && !pointless && !self.rests_on_fit(from, count)
    }
}
