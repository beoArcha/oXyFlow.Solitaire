use super::{Columns, Dest, Foundations, Talon, tableau, transfer};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::search::MoveSink;

pub(in crate::solver_models) fn talon_parts<
    const COLUMNS: usize,
    const DEPTH: usize,
    const TALON: usize,
>(
    piles: &[PileSnapshot],
) -> Option<(Columns<COLUMNS, DEPTH>, Talon<TALON>, Foundations)> {
    Some((
        Columns::from_piles(piles)?,
        Talon::from_piles(piles)?,
        Foundations::from_piles(piles)?,
    ))
}

#[inline]
pub(in crate::solver_models) fn same_talon_parts<
    const COLUMNS: usize,
    const DEPTH: usize,
    const TALON: usize,
>(
    foundations: (&Foundations, &Foundations),
    columns: (&Columns<COLUMNS, DEPTH>, &Columns<COLUMNS, DEPTH>),
    talon: (&Talon<TALON>, &Talon<TALON>),
) -> bool {
    foundations.0.heights() == foundations.1.heights()
        && columns.0.same(columns.1)
        && talon.0.same(talon.1)
}

#[inline]
pub(in crate::solver_models) fn play_up<const COLUMNS: usize, const DEPTH: usize>(
    columns: &mut Columns<COLUMNS, DEPTH>,
    foundations: &mut Foundations,
    from: usize,
    sink: &mut impl MoveSink,
) {
    if let Some(card) = columns.top(from) {
        sink.emit(|| transfer(tableau(from), foundations.pile_for(card), 1));
        columns.pop(from);
        foundations.place(card);
    }
}

#[inline]
pub(in crate::solver_models) fn play_down<const COLUMNS: usize, const DEPTH: usize>(
    foundations: &mut Foundations,
    columns: &mut Columns<COLUMNS, DEPTH>,
    suit: u8,
    to: usize,
    sink: &mut impl MoveSink,
) {
    if let Some(card) = foundations.top(suit) {
        let from = foundations.pile_for(card);
        sink.emit(|| transfer(from, tableau(to), 1));
        foundations.lift(suit);
        columns.push(to, card);
    }
}

#[inline]
pub(in crate::solver_models) fn play_waste<
    const COLUMNS: usize,
    const DEPTH: usize,
    const TALON: usize,
>(
    talon: &mut Talon<TALON>,
    foundations: &mut Foundations,
    columns: &mut Columns<COLUMNS, DEPTH>,
    to: Dest,
    sink: &mut impl MoveSink,
) {
    let Some(card) = talon.waste_top() else {
        return;
    };
    match to {
        Dest::Foundation => {
            sink.emit(|| transfer(PileRef::Waste, foundations.pile_for(card), 1));
            foundations.place(card);
        }
        Dest::Column(column) => {
            let column = usize::from(column);
            sink.emit(|| transfer(PileRef::Waste, tableau(column), 1));
            columns.push(column, card);
        }
    }
    talon.pop_waste();
}
