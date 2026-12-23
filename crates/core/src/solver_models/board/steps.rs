use super::Columns;
use crate::solver_models::search::Field;

/// Where a card played from the waste goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Dest {
    Foundation,
    Column(u8),
}

#[inline]
pub(in crate::solver_models) fn pack_talon(
    draws_field: Field,
    columns: usize,
    column_field: Field,
    draws: u8,
    to: Dest,
) -> Option<u16> {
    let dest = match to {
        Dest::Foundation => u16::try_from(columns).ok()?,
        Dest::Column(column) => column_field.checked(column)?,
    };
    Some(draws_field.checked(draws)? | (dest << draws_field.bits))
}

#[inline]
pub(in crate::solver_models) fn unpack_talon(
    draws_field: Field,
    dest_field: Field,
    columns: usize,
    raw: &mut u16,
) -> Option<(u8, Dest)> {
    let draws = draws_field.take(raw)?;
    let to = match dest_field.take(raw)? {
        dest if usize::from(dest) == columns => Dest::Foundation,
        column => Dest::Column(column),
    };
    Some((draws, to))
}

#[inline]
pub(in crate::solver_models) fn pack_down(
    suit_field: Field,
    column_field: Field,
    suit: u8,
    to: u8,
) -> Option<u16> {
    Some(suit_field.checked(suit)? | (column_field.checked(to)? << suit_field.bits))
}

#[inline]
pub(in crate::solver_models) fn unpack_down(
    suit_field: Field,
    column_field: Field,
    raw: &mut u16,
) -> Option<(u8, u8)> {
    Some((suit_field.take(raw)?, column_field.take(raw)?))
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
            visit(u8::try_from(to).unwrap_or(u8::MAX));
        }
    }
}
