use super::super::position::{COLUMN_CAPACITY, COLUMNS};
use super::{MAX_DRAWS, Step};
use crate::solver::board::{pack_talon, unpack_talon};
use crate::solver::search::{Field, pack_run, unpack_run};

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

impl Step {
    pub(in crate::solver::canfield) fn pack(self) -> Option<u16> {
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

    pub(in crate::solver::canfield) fn unpack(mut raw: u16) -> Option<Self> {
        let step = match TAG.take(&mut raw)? {
            TAG_RUN => {
                let (from, to, count) = unpack_run((COLUMN, CARDS), &mut raw)?;
                Self::Run { from, to, count }
            }
            TAG_UP => Self::Up {
                from: COLUMN.take(&mut raw)?,
            },
            tag => {
                let (draws, to) = unpack_talon(DRAWS, DEST, COLUMNS, &mut raw)?;
                match (tag, draws) {
                    (TAG_TALON, _) => Self::Talon { draws, to },
                    (_, 0) => Self::Reserve { to },
                    _ => return None,
                }
            }
        };
        (raw == 0).then_some(step)
    }
}
