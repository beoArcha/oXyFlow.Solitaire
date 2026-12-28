//! The parts a table of cards is made of, for the solver models: foundations, columns and a talon.
//! A model puts together the parts its game has and adds its rules; no part knows a game.

mod columns;
mod foundations;
mod layout;
mod play;
mod steps;
mod talon;
#[cfg(test)]
mod tests;

pub(super) use columns::Columns;
pub(super) use foundations::{Foundations, SUITS};
pub(in crate::solver_models) use layout::{
    BLACK_SUITS, FULL_DECK_BITS, RED_SUITS, Unplaced, read_root_columns, read_root_columns_for,
    root_column_state, root_column_state_for,
};
pub(in crate::solver_models) use play::{
    play_down, play_up, play_waste, same_talon_parts, talon_parts,
};
pub(in crate::solver_models) use steps::{
    Dest, EXPOSING_ACCEPTED_SCORE, RETREAT_SCORE, TableStep, TableStepFields, collect_direct,
    collect_placements, for_accepted_columns, pack_talon, score_talon, score_up, score_whole_stack,
    unpack_talon,
};
pub(super) use talon::Talon;

use super::face::{Face, NONE, RANKS};
use super::search::MoveSink;
use crate::moves::Move;
use crate::pile::PileRef;

pub(super) fn tableau(column: usize) -> PileRef {
    PileRef::Tableau(u8::try_from(column).unwrap_or(u8::MAX))
}

pub(super) fn cell(index: usize) -> PileRef {
    PileRef::Cell(u8::try_from(index).unwrap_or(u8::MAX))
}

pub(super) fn transfer(from: PileRef, to: PileRef, count: u8) -> Move {
    Move::Transfer { from, to, count }
}

#[inline]
fn settle_column_step<const COLUMNS: usize, const DEPTH: usize>(
    foundations: &mut Foundations,
    columns: &mut Columns<COLUMNS, DEPTH>,
    active_columns: usize,
    is_safe: &impl Fn(&Foundations, Face) -> bool,
    sink: &mut impl MoveSink,
) -> bool {
    let home = (0..active_columns).find_map(|column| {
        let card = columns.top(column)?;
        (foundations.accepts(card) && is_safe(foundations, card)).then_some((column, card))
    });
    let Some((column, card)) = home else {
        return false;
    };
    sink.emit(|| transfer(tableau(column), foundations.pile_for(card), 1));
    columns.pop(column);
    foundations.place(card);
    true
}

#[inline]
fn settle_cell_step(
    foundations: &mut Foundations,
    cells: &mut [Face],
    is_safe: &impl Fn(&Foundations, Face) -> bool,
    sink: &mut impl MoveSink,
) -> bool {
    let home = cells.iter().enumerate().find_map(|(index, &card)| {
        (card != NONE && foundations.accepts(card) && is_safe(foundations, card))
            .then_some((index, card))
    });
    let Some((index, card)) = home else {
        return false;
    };
    sink.emit(|| transfer(cell(index), foundations.pile_for(card), 1));
    cells[index] = NONE;
    foundations.place(card);
    true
}

#[inline]
fn settle_waste_step<const TALON: usize>(
    foundations: &mut Foundations,
    talon: &mut Talon<TALON>,
    is_safe: &impl Fn(&Foundations, Face) -> bool,
    sink: &mut impl MoveSink,
) -> bool {
    let Some(card) = talon
        .waste_top()
        .filter(|&card| foundations.accepts(card) && is_safe(foundations, card))
    else {
        return false;
    };
    sink.emit(|| transfer(PileRef::Waste, foundations.pile_for(card), 1));
    talon.pop_waste();
    foundations.place(card);
    true
}

/// Plays the waste top (when `settle_waste` is set) and the column tops onto the foundations as
/// long as `is_safe` says that the card never has to come back, the waste first and then the first
/// column that has one. When a card is safe depends on the rules of the game, so one game's test
/// must never serve another.
#[inline]
pub(super) fn settle_foundations<const COLUMNS: usize, const DEPTH: usize, const TALON: usize>(
    foundations: &mut Foundations,
    columns: &mut Columns<COLUMNS, DEPTH>,
    talon: &mut Talon<TALON>,
    settle_waste: bool,
    is_safe: impl Fn(&Foundations, Face) -> bool,
    sink: &mut impl MoveSink,
) {
    while (settle_waste && settle_waste_step(foundations, talon, &is_safe, sink))
        || settle_column_step(foundations, columns, COLUMNS, &is_safe, sink)
    {}
}

/// Plays safe column tops and cell cards onto the foundations without a talon, columns first and
/// then the first cell that holds one.
#[inline]
pub(super) fn settle_with_cells<const COLUMNS: usize, const DEPTH: usize>(
    foundations: &mut Foundations,
    columns: &mut Columns<COLUMNS, DEPTH>,
    active_columns: usize,
    cells: &mut [Face],
    is_safe: impl Fn(&Foundations, Face) -> bool,
    sink: &mut impl MoveSink,
) {
    while settle_column_step(foundations, columns, active_columns, &is_safe, sink)
        || settle_cell_step(foundations, cells, &is_safe, sink)
    {}
}

/// Sum of cards sitting above each unfinished foundation's next wanted card across active columns.
#[inline]
pub(super) fn buried_work<const COLUMNS: usize, const DEPTH: usize>(
    foundations: &Foundations,
    columns: &Columns<COLUMNS, DEPTH>,
    active_columns: usize,
) -> usize {
    let heights = foundations.heights();
    (0..SUITS)
        .filter(|&suit| heights[suit] < RANKS)
        .map(|suit| {
            let wanted = u8::try_from(suit).unwrap_or(0) * RANKS + heights[suit];
            columns.cards_above(active_columns, wanted).unwrap_or(0)
        })
        .sum()
}
