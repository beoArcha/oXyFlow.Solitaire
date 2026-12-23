use super::super::position::{COLUMN_CAPACITY, COLUMNS, TALON_CAPACITY};
use super::Step;
use crate::solver_models::board::{SUITS, pack_down, pack_talon, unpack_down, unpack_talon};
use crate::solver_models::search::{Field, pack_run, unpack_run};

const TAG: Field = Field::below(4);
const TAG_GROUP: u8 = 0;
const TAG_UP: u8 = 1;
const TAG_TALON: u8 = 2;
const TAG_DOWN: u8 = 3;
const COLUMN: Field = Field::below(COLUMNS);
const CARDS: Field = Field::below(COLUMN_CAPACITY + 1);
const DRAWS: Field = Field::below(TALON_CAPACITY + 1);
/// A column, or [`COLUMNS`] for the foundation.
const DEST: Field = Field::below(COLUMNS + 1);
const SUIT: Field = Field::below(SUITS);

const _: () = {
    assert!(TAG.bits + 2 * COLUMN.bits + CARDS.bits <= u16::BITS);
    assert!(TAG.bits + DRAWS.bits + DEST.bits <= u16::BITS);
    assert!(TAG.bits + SUIT.bits + COLUMN.bits <= u16::BITS);
};

fn pack_tableau(step: Step) -> Option<(u8, u16)> {
    match step {
        Step::Group { from, to, count } => {
            Some((TAG_GROUP, pack_run((COLUMN, CARDS), (from, to, count))?))
        }
        Step::Up { from } => Some((TAG_UP, COLUMN.checked(from)?)),
        Step::Talon { .. } | Step::Down { .. } => None,
    }
}

fn pack_other(step: Step) -> Option<(u8, u16)> {
    match step {
        Step::Talon { draws, to } => {
            Some((TAG_TALON, pack_talon(DRAWS, COLUMNS, COLUMN, draws, to)?))
        }
        Step::Down { suit, to } => Some((TAG_DOWN, pack_down(SUIT, COLUMN, suit, to)?)),
        Step::Group { .. } | Step::Up { .. } => None,
    }
}

fn unpack_tableau(tag: u8, raw: &mut u16) -> Option<Step> {
    if tag == TAG_GROUP {
        let (from, to, count) = unpack_run((COLUMN, CARDS), raw)?;
        return Some(Step::Group { from, to, count });
    }
    Some(Step::Up {
        from: COLUMN.take(raw)?,
    })
}

fn unpack_other(tag: u8, raw: &mut u16) -> Option<Step> {
    if tag == TAG_TALON {
        let (draws, to) = unpack_talon(DRAWS, DEST, COLUMNS, raw)?;
        return Some(Step::Talon { draws, to });
    }
    let (suit, to) = unpack_down(SUIT, COLUMN, raw)?;
    Some(Step::Down { suit, to })
}

impl Step {
    pub(in crate::solver_models::yukon) fn pack(self) -> Option<u16> {
        let (tag, payload) = match self {
            Self::Group { .. } | Self::Up { .. } => pack_tableau(self)?,
            Self::Talon { .. } | Self::Down { .. } => pack_other(self)?,
        };
        Some(u16::from(tag) | (payload << TAG.bits))
    }

    pub(in crate::solver_models::yukon) fn unpack(mut raw: u16) -> Option<Self> {
        let tag = TAG.take(&mut raw)?;
        let step = if tag <= TAG_UP {
            unpack_tableau(tag, &mut raw)?
        } else {
            unpack_other(tag, &mut raw)?
        };
        (raw == 0).then_some(step)
    }
}
