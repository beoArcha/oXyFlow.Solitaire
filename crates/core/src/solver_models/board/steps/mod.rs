//! Shared search steps for tables of columns, foundations and a talon. A model passes its column
//! acceptance and retreat rules, and keeps its own talon drawing logic.

mod pack;
mod score;
mod talon_pack;

pub(in crate::solver_models) use pack::TableStepFields;
pub(in crate::solver_models) use score::{
    EXPOSING_ACCEPTED_SCORE, RETREAT_SCORE, score_talon, score_up, score_whole_stack,
};
pub(in crate::solver_models) use talon_pack::{pack_talon, unpack_talon};

use super::{Columns, Foundations, SUITS, Talon};
use crate::solver_models::face::Face;
use crate::solver_models::search::StepBuf;

/// Where a card played from the waste goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Dest {
    Foundation,
    Column(u8),
}

/// The common shape of a search edge on a table with columns, foundations and a talon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum TableStep {
    /// The top `count` face-up cards of a column onto another column.
    Stack { from: u8, to: u8, count: u8 },
    /// The top card of a column onto its foundation.
    Up { from: u8 },
    /// `draws` stock moves, then the waste top to `to`. `draws` is 0 for the current waste top.
    Talon { draws: u8, to: Dest },
    /// The top card of the foundation of `suit` back onto a column.
    Down { suit: u8, to: u8 },
}

fn index(value: usize) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

#[inline]
pub(in crate::solver_models) fn for_accepted_columns<const COLUMNS: usize, const DEPTH: usize>(
    columns: &Columns<COLUMNS, DEPTH>,
    accepts: impl Fn(usize) -> bool,
    mut visit: impl FnMut(u8),
) {
    let first_empty = columns.first_empty();
    for to in 0..COLUMNS {
        let empty = columns.is_empty(to);
        if accepts(to) && (!empty || first_empty == Some(to)) {
            visit(index(to));
        }
    }
}

#[inline]
fn collect_column_moves<const COLUMNS: usize, const DEPTH: usize, S>(
    columns: &Columns<COLUMNS, DEPTH>,
    foundations: &Foundations,
    from: usize,
    accepts: &impl Fn(usize, Face) -> bool,
    map: &impl Fn(TableStep) -> S,
    out: &mut StepBuf<S>,
) {
    if columns
        .top(from)
        .is_some_and(|top| foundations.accepts(top))
    {
        out.push(map(TableStep::Up { from: index(from) }));
    }
    for (count, &card) in (1..).zip(columns.face_up(from).iter().rev()) {
        for_accepted_columns(
            columns,
            |to| to != from && accepts(to, card),
            |to| {
                out.push(map(TableStep::Stack {
                    from: index(from),
                    to,
                    count,
                }));
            },
        );
    }
}

/// Pushes the plays of `card`, the waste top reached after `draws` stock moves.
#[inline]
pub(in crate::solver_models) fn collect_placements<const COLUMNS: usize, const DEPTH: usize, S>(
    columns: &Columns<COLUMNS, DEPTH>,
    foundations: &Foundations,
    card: Face,
    draws: u8,
    accepts: impl Fn(usize, Face) -> bool,
    map: impl Fn(TableStep) -> S,
    out: &mut StepBuf<S>,
) {
    if foundations.accepts(card) {
        out.push(map(TableStep::Talon {
            draws,
            to: Dest::Foundation,
        }));
    }
    for_accepted_columns(
        columns,
        |to| accepts(to, card),
        |to| {
            out.push(map(TableStep::Talon {
                draws,
                to: Dest::Column(to),
            }));
        },
    );
}

#[inline]
fn collect_retreats<const COLUMNS: usize, const DEPTH: usize, S>(
    columns: &Columns<COLUMNS, DEPTH>,
    foundations: &Foundations,
    include_retreat: &impl Fn(&Foundations, Face) -> bool,
    accepts: &impl Fn(usize, Face) -> bool,
    map: &impl Fn(TableStep) -> S,
    out: &mut StepBuf<S>,
) {
    for suit in 0..index(SUITS) {
        let Some(card) = foundations.top(suit) else {
            continue;
        };
        if !include_retreat(foundations, card) {
            continue;
        }
        for_accepted_columns(
            columns,
            |to| accepts(to, card),
            |to| out.push(map(TableStep::Down { suit, to })),
        );
    }
}

/// Pushes every direct move (columns, current waste top, and allowed foundation retreats), each
/// once (onto an empty column, only the first).
#[inline]
pub(in crate::solver_models) fn collect_direct<
    const COLUMNS: usize,
    const DEPTH: usize,
    const TALON: usize,
    S,
>(
    columns: &Columns<COLUMNS, DEPTH>,
    foundations: &Foundations,
    talon: &Talon<TALON>,
    include_retreat: impl Fn(&Foundations, Face) -> bool,
    accepts: impl Fn(usize, Face) -> bool,
    map: impl Fn(TableStep) -> S,
    out: &mut StepBuf<S>,
) {
    for from in 0..COLUMNS {
        collect_column_moves(columns, foundations, from, &accepts, &map, out);
    }
    if let Some(card) = talon.waste_top() {
        collect_placements(columns, foundations, card, 0, &accepts, &map, out);
    }
    collect_retreats(columns, foundations, &include_retreat, &accepts, &map, out);
}
