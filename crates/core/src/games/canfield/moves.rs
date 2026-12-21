//! Move generation, hints and forced finish of Canfield.

use super::{COLUMNS, Canfield, FOUNDATIONS};
use crate::card::Card;
use crate::games::finish::{first_to_foundation, greedy_finish};
use crate::games::{index_ref, ranked_hints, transfers_from};
use crate::moves::Move;
use crate::pile::PileRef;
use crate::rules;

type HintRule = fn(&Canfield, PileRef, PileRef, u8) -> bool;

/// Hint priorities, best first. Only transfers are ranked; `Move::Stock` is added last when the
/// talon may still supply a useful card.
const HINT_RULES: [HintRule; 6] = [
    Canfield::reserve_to_foundation,
    Canfield::to_foundation,
    Canfield::reserve_to_column,
    Canfield::column_exposes_reserve,
    Canfield::run_onto_column,
    Canfield::waste_to_column,
];

fn sources() -> impl Iterator<Item = PileRef> {
    let columns = (0..COLUMNS).map(|i| PileRef::Tableau(index_ref(i)));
    [PileRef::Cell(0), PileRef::Waste]
        .into_iter()
        .chain(columns)
}

fn targets() -> impl Iterator<Item = PileRef> {
    let foundations = (0..FOUNDATIONS).map(|i| PileRef::Foundation(index_ref(i)));
    let columns = (0..COLUMNS).map(|i| PileRef::Tableau(index_ref(i)));
    foundations.chain(columns)
}

impl Canfield {
    /// Every move [`Canfield::execute`] accepts.
    pub(super) fn enumerate_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        if self.talon.can_draw_or_recycle() {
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

    /// Ranked fallback hint candidates: foundations (reserve first), reserve onto a column, a
    /// whole column move that pulls a reserve card, a column build onto an occupied column, waste
    /// onto a column, then the stock while it may still help. Never moves a whole column into an
    /// empty column.
    pub(super) fn suggestions(&self) -> Vec<Move> {
        let moves = self.enumerate_moves();
        let mut ranked = ranked_hints(self, &moves, &HINT_RULES);
        if moves.contains(&Move::Stock) && self.stock_is_useful() {
            ranked.push(Move::Stock);
        }
        ranked
    }

    /// When both stock and waste are empty, greedily sends cards from the reserve and column tops
    /// to the foundations; returns `Some` only if that closure empties the whole table.
    pub(super) fn finishing_moves(&self) -> Option<Vec<Move>> {
        if !self.talon.is_empty() {
            return None;
        }
        greedy_finish(self, |game| first_to_foundation(&game.enumerate_moves()))
    }

    fn stock_is_useful(&self) -> bool {
        self.talon.recycles() == 0
            || self
                .talon
                .stock()
                .iter()
                .chain(self.talon.waste())
                .any(|&card| self.card_is_of_use(card))
    }

    fn card_is_of_use(&self, card: Card) -> bool {
        self.foundations.any_accepts(card)
            || self.columns.iter().any(|col| {
                col.last()
                    .is_some_and(|&top| rules::fits_alternating_wrap(top, card))
            })
            || (self.reserve.is_empty() && self.columns.iter().any(Vec::is_empty))
    }

    fn reserve_to_foundation(&self, from: PileRef, to: PileRef, _count: u8) -> bool {
        from == PileRef::Cell(0) && to.is_foundation()
    }

    fn to_foundation(&self, _from: PileRef, to: PileRef, _count: u8) -> bool {
        to.is_foundation()
    }

    fn reserve_to_column(&self, from: PileRef, to: PileRef, _count: u8) -> bool {
        from == PileRef::Cell(0) && to.is_tableau()
    }

    fn column_exposes_reserve(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        !self.reserve.is_empty()
            && self.run_onto_column(from, to, count)
            && self.is_whole(from, count)
    }

    fn run_onto_column(&self, from: PileRef, to: PileRef, count: u8) -> bool {
        from.is_tableau()
            && self
                .column(to)
                .is_some_and(|col| !col.is_empty() || !self.is_whole(from, count))
    }

    fn waste_to_column(&self, from: PileRef, to: PileRef, _count: u8) -> bool {
        from == PileRef::Waste && to.is_tableau()
    }

    fn is_whole(&self, pile: PileRef, count: u8) -> bool {
        self.column(pile)
            .is_some_and(|col| col.len() == usize::from(count))
    }
}
