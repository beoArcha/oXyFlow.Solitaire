//! Move generation and the hint of Klondike.

use super::{COLUMNS, FOUNDATIONS, Klondike, index_ref};
use crate::card::{Card, Rank};
use crate::games::{ranked_hints, transfers_from};
use crate::moves::Move;
use crate::pile::PileRef;
use crate::rules;

type HintRule = fn(&Klondike, PileRef, PileRef, u8) -> bool;

/// Hint priorities, best first. Only transfers are ranked; `Move::Stock` is the fallback
/// when it may still bring a useful card.
const HINT_RULES: [HintRule; 4] = [
    Klondike::to_foundation,
    Klondike::run_onto_column,
    Klondike::waste_to_column,
    Klondike::king_reveals_card,
];

fn sources() -> impl Iterator<Item = PileRef> {
    let columns = (0..COLUMNS).map(|i| PileRef::Tableau(index_ref(i)));
    let foundations = (0..FOUNDATIONS).map(|i| PileRef::Foundation(index_ref(i)));
    std::iter::once(PileRef::Waste)
        .chain(columns)
        .chain(foundations)
}

fn targets() -> impl Iterator<Item = PileRef> {
    let foundations = (0..FOUNDATIONS).map(|i| PileRef::Foundation(index_ref(i)));
    let columns = (0..COLUMNS).map(|i| PileRef::Tableau(index_ref(i)));
    foundations.chain(columns)
}

impl Klondike {
    /// Every move [`Klondike::execute`] accepts: the stock move and each valid transfer of every
    /// count from every source onto every target.
    pub(super) fn enumerate_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        if !self.stock.is_empty() || (!self.waste.is_empty() && self.recycle_allowed()) {
            moves.push(Move::Stock);
        }
        for from in sources() {
            let available = self.movable(from).map_or(0, <[_]>::len);
            moves.extend(transfers_from(from, available, targets, |to, count| {
                self.check_transfer(from, to, count).is_ok()
            }));
        }
        moves
    }

    /// The hint candidates: a foundation move, then a whole run onto a column, then the waste onto
    /// a column, then a king that uncovers a face-down card, then a foundation take-back that
    /// enables a gain, then the stock when it may still bring a useful card. Never a king from the
    /// bottom of a column to an empty column, or part of a run.
    pub(super) fn suggestions(&self) -> Vec<Move> {
        let moves = self.enumerate_moves();
        let mut ranked = ranked_hints(self, &moves, &HINT_RULES);
        ranked.extend(self.useful_take_backs(&moves));
        if moves.contains(&Move::Stock) && self.stock_is_useful() {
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
            || (0..COLUMNS)
                .map(|i| PileRef::Tableau(index_ref(i)))
                .any(|from| from != to && self.column_gains_onto(next, from, to))
    }

    fn waste_gains_onto(&self, next: &Self, to: PileRef) -> bool {
        next.check_transfer(PileRef::Waste, to, 1).is_ok()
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

    fn stock_is_useful(&self) -> bool {
        self.recycles == 0
            || self
                .stock
                .iter()
                .chain(&self.waste)
                .any(|&card| self.card_is_of_use(card))
    }

    fn card_is_of_use(&self, card: Card) -> bool {
        self.foundation_takes(card)
            || self.face_up_column_takes(card)
            || self.possible_empty_column_takes(card)
    }

    fn foundation_takes(&self, card: Card) -> bool {
        self.foundations
            .iter()
            .any(|pile| rules::builds_foundation_up(pile, card))
    }

    fn face_up_column_takes(&self, card: Card) -> bool {
        self.columns.iter().any(|column| {
            column
                .up
                .iter()
                .any(|&top| rules::fits_alternating(top, card))
        })
    }

    fn possible_empty_column_takes(&self, card: Card) -> bool {
        let allowed = self.any_empty || card.rank == Rank::King;
        allowed && self.columns.iter().any(|column| column.down.is_empty())
    }

    fn to_foundation(&self, from: PileRef, to: PileRef, _count: u8) -> bool {
        matches!(from, PileRef::Waste | PileRef::Tableau(_)) && matches!(to, PileRef::Foundation(_))
    }

    fn moves_whole_run(&self, from: PileRef, count: u8) -> bool {
        self.column(from)
            .is_some_and(|column| column.up.len() == usize::from(count))
    }

    fn column_is_empty(&self, pile: PileRef) -> bool {
        self.column(pile).is_some_and(|column| column.up.is_empty())
    }

    fn run_onto_column(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        self.column(to).is_some() && !self.column_is_empty(to) && self.moves_whole_run(from, count)
    }

    fn waste_to_column(&self, from: PileRef, to: PileRef, _count: u8) -> bool {
        from == PileRef::Waste && matches!(to, PileRef::Tableau(_))
    }

    fn king_reveals_card(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        let hides_card = self
            .column(from)
            .is_some_and(|column| !column.down.is_empty());
        self.column_is_empty(to) && self.moves_whole_run(from, count) && hides_card
    }
}
