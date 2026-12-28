use super::Dest;
use crate::solver_models::search::Field;

/// Packs `draws` and a destination (`Dest::Column` or `columns` for `Dest::Foundation`).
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

/// Unpacks `draws` and a destination written by [`pack_talon`].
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
