use super::Dest;
use crate::solver_models::board::Columns;

/// Score of a foundation card taken back: worth searching, but tried last.
pub(in crate::solver_models) const RETREAT_SCORE: u32 = 50;
/// Score of a column card going home that turns over a face-down card.
const REVEALING_UP_SCORE: u32 = 900;
/// Score of a column card going home that turns over nothing.
const PLAIN_UP_SCORE: u32 = 800;
/// Score of a talon card straight to its foundation.
const TALON_TO_FOUNDATION_SCORE: u32 = 750;
/// Score of a partial column move that exposes a card the foundation accepts.
pub(in crate::solver_models) const EXPOSING_ACCEPTED_SCORE: u32 = 700;
/// Score of a talon card onto an empty column.
const TALON_TO_EMPTY_SCORE: u32 = 650;
/// Score of a talon card onto an occupied column.
const TALON_TO_COLUMN_SCORE: u32 = 600;
/// Score of a whole-column move that reveals a face-down card, before the per-card bonus.
const REVEALING_STACK_BASE: u32 = 1000;
/// Bonus for each face-down card a revealing whole-column move turns over.
const PER_HIDDEN_REVEALED: u32 = 30;

#[inline]
pub(in crate::solver_models) fn score_up<const COLUMNS: usize, const DEPTH: usize>(
    columns: &Columns<COLUMNS, DEPTH>,
    from: usize,
) -> u32 {
    let reveals = columns.face_up(from).len() == 1 && columns.hidden(from) > 0;
    if reveals {
        REVEALING_UP_SCORE
    } else {
        PLAIN_UP_SCORE
    }
}

#[inline]
pub(in crate::solver_models) fn score_talon<const COLUMNS: usize, const DEPTH: usize>(
    columns: &Columns<COLUMNS, DEPTH>,
    draws: u8,
    to: Dest,
    per_draw: u32,
) -> u32 {
    let base = match to {
        Dest::Foundation => TALON_TO_FOUNDATION_SCORE,
        Dest::Column(column) if columns.is_empty(usize::from(column)) => TALON_TO_EMPTY_SCORE,
        Dest::Column(_) => TALON_TO_COLUMN_SCORE,
    };
    base.saturating_sub(per_draw * u32::from(draws))
}

#[inline]
pub(in crate::solver_models) fn score_whole_stack(
    hidden: u8,
    to_empty: bool,
    plain_score: u32,
) -> Option<u32> {
    match hidden {
        0 if to_empty => None,
        0 => Some(plain_score),
        _ => Some(REVEALING_STACK_BASE + PER_HIDDEN_REVEALED * u32::from(hidden)),
    }
}
