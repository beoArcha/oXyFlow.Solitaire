use super::super::position::{COLUMN_CAPACITY, COLUMNS};
use super::{MAX_DRAWS, Step};
use crate::solver_models::board::{pack_talon, unpack_talon};
use crate::solver_models::search::{Field, pack_run, unpack_run};

const TAG: Field = Field::below(4);
const TAG_RUN: u8 = 0;
const TAG_UP: u8 = 1;
const TAG_RESERVE: u8 = 2;
const TAG_TALON: u8 = 3;
const COLUMN: Field = Field::below(COLUMNS);
const CARDS: Field = Field::below(COLUMN_CAPACITY + 1);
const DRAWS: Field = Field::below(MAX_DRAWS as usize + 1);
/// A column, or [`COLUMNS`] for the foundation.
const DEST: Field = Field::below(COLUMNS + 1);

const _: () = {
    assert!(TAG.bits + 2 * COLUMN.bits + CARDS.bits <= u16::BITS);
    assert!(TAG.bits + DRAWS.bits + DEST.bits <= u16::BITS);
};

fn unpack_payload(tag: u8, raw: &mut u16) -> Option<Step> {
    match tag {
        TAG_RUN => {
            let (from, to, count) = unpack_run((COLUMN, CARDS), raw)?;
            Some(Step::Run { from, to, count })
        }
        TAG_UP => COLUMN.take(raw).map(|from| Step::Up { from }),
        _ => unpack_placed(tag, raw),
    }
}

fn unpack_placed(tag: u8, raw: &mut u16) -> Option<Step> {
    let (draws, to) = unpack_talon(DRAWS, DEST, COLUMNS, raw)?;
    match (tag, draws) {
        (TAG_TALON, _) => Some(Step::Talon { draws, to }),
        (TAG_RESERVE, 0) => Some(Step::Reserve { to }),
        _ => None,
    }
}

impl Step {
    pub(in crate::solver_models::canfield) fn pack(self) -> Option<u16> {
        let talon = |draws, to| pack_talon(DRAWS, COLUMNS, COLUMN, draws, to);
        let (tag, payload) = match self {
            Self::Run { from, to, count } => {
                (TAG_RUN, pack_run((COLUMN, CARDS), (from, to, count)))
            }
            Self::Up { from } => (TAG_UP, COLUMN.checked(from)),
            Self::Reserve { to } => (TAG_RESERVE, talon(0, to)),
            Self::Talon { draws, to } => (TAG_TALON, talon(draws, to)),
        };
        Some(u16::from(tag) | (payload? << TAG.bits))
    }

    pub(in crate::solver_models::canfield) fn unpack(mut raw: u16) -> Option<Self> {
        let tag = TAG.take(&mut raw)?;
        let step = unpack_payload(tag, &mut raw)?;
        (raw == 0).then_some(step)
    }
}
