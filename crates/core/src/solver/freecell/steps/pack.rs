//! Packing and unpacking helpers for FreeCell [`Step`].

use super::{CELL, COLUMN, Step, TAG_FROM_CELL, TAG_TO_CELL, TAG_UP, TAG_UP_CELL};

fn pack_up(step: Step) -> Option<(u8, u16)> {
    match step {
        Step::Up { from } => Some((TAG_UP, COLUMN.checked(from)?)),
        Step::UpCell { cell } => Some((TAG_UP_CELL, CELL.checked(cell)?)),
        _ => None,
    }
}

pub(super) fn pack_other(step: Step) -> Option<(u8, u16)> {
    match step {
        Step::ToCell { from } => Some((TAG_TO_CELL, COLUMN.checked(from)?)),
        Step::FromCell { cell, to } => Some((
            TAG_FROM_CELL,
            CELL.checked(cell)? | (COLUMN.checked(to)? << CELL.bits),
        )),
        other => pack_up(other),
    }
}

fn unpack_up(tag: u8, raw: &mut u16) -> Option<Step> {
    match tag {
        TAG_UP => Some(Step::Up {
            from: COLUMN.take(raw)?,
        }),
        TAG_UP_CELL => Some(Step::UpCell {
            cell: CELL.take(raw)?,
        }),
        _ => None,
    }
}

pub(super) fn unpack_other(tag: u8, raw: &mut u16) -> Option<Step> {
    match tag {
        TAG_TO_CELL => Some(Step::ToCell {
            from: COLUMN.take(raw)?,
        }),
        TAG_FROM_CELL => Some(Step::FromCell {
            cell: CELL.take(raw)?,
            to: COLUMN.take(raw)?,
        }),
        _ => unpack_up(tag, raw),
    }
}
