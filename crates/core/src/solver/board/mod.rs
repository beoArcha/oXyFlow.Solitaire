//! The parts a table of cards is made of, for the solver models: foundations, columns and a talon.
//! A model puts together the parts its game has and adds its rules; no part knows a game.

mod columns;
mod foundations;
mod talon;
#[cfg(test)]
mod tests;

pub(super) use columns::Columns;
pub(super) use foundations::{Foundations, SUITS};
pub(super) use talon::Talon;

use super::face::Face;
use super::search::MoveSink;
use crate::moves::Move;
use crate::pile::PileRef;

pub(super) fn tableau(column: usize) -> PileRef {
    PileRef::Tableau(u8::try_from(column).unwrap_or(u8::MAX))
}

pub(super) fn transfer(from: PileRef, to: PileRef, count: u8) -> Move {
    Move::Transfer { from, to, count }
}

/// Plays the waste top and the column tops onto the foundations as long as `is_safe` says that the
/// card never has to come back, the waste first and then the first column that has one. When a card
/// is safe depends on the rules of the game, so one game's test must never serve another.
pub(super) fn settle_foundations<const COLUMNS: usize, const DEPTH: usize, const TALON: usize>(
    foundations: &mut Foundations,
    columns: &mut Columns<COLUMNS, DEPTH>,
    talon: &mut Talon<TALON>,
    is_safe: impl Fn(&Foundations, Face) -> bool,
    sink: &mut impl MoveSink,
) {
    loop {
        let goes_home = |&card: &Face| foundations.accepts(card) && is_safe(foundations, card);
        if let Some(card) = talon.waste_top().filter(goes_home) {
            sink.emit(|| transfer(PileRef::Waste, foundations.pile_for(card), 1));
            talon.pop_waste();
            foundations.place(card);
            continue;
        }
        let home =
            (0..COLUMNS).find_map(|column| Some((column, columns.top(column).filter(goes_home)?)));
        let Some((column, card)) = home else {
            return;
        };
        sink.emit(|| transfer(tableau(column), foundations.pile_for(card), 1));
        columns.pop(column);
        foundations.place(card);
    }
}
