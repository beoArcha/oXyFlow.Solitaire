//! 16-bit step packing for the Scorpion family (`Deal`, `Reserve`, `Group`).

use super::super::position::{COLUMN_CAPACITY, MAX_COLUMNS, MAX_RESERVES};
use super::Step;
use crate::solver_models::search::{Field, pack_run, unpack_run};

const TAG: Field = Field::below(3);
const TAG_DEAL: u8 = 0;
const TAG_RESERVE: u8 = 1;
const TAG_GROUP: u8 = 2;
const COLUMN: Field = Field::below(MAX_COLUMNS);
const CARDS: Field = Field::below(COLUMN_CAPACITY + 1);
const RESERVE: Field = Field::below(MAX_RESERVES);

const _: () = {
    assert!(TAG.bits + RESERVE.bits + COLUMN.bits <= u16::BITS);
    assert!(TAG.bits + 2 * COLUMN.bits + CARDS.bits <= u16::BITS);
};

fn pack_payload(step: Step) -> Option<(u8, u16)> {
    match step {
        Step::Deal => Some((TAG_DEAL, 0)),
        Step::Reserve { cell, to } => Some((
            TAG_RESERVE,
            RESERVE.checked(cell)? | (COLUMN.checked(to)? << RESERVE.bits),
        )),
        Step::Group { from, to, count } => {
            Some((TAG_GROUP, pack_run((COLUMN, CARDS), (from, to, count))?))
        }
    }
}

fn unpack_payload(tag: u8, raw: &mut u16) -> Option<Step> {
    match tag {
        TAG_DEAL => Some(Step::Deal),
        TAG_RESERVE => Some(Step::Reserve {
            cell: RESERVE.take(raw)?,
            to: COLUMN.take(raw)?,
        }),
        TAG_GROUP => {
            let (from, to, count) = unpack_run((COLUMN, CARDS), raw)?;
            Some(Step::Group { from, to, count })
        }
        _ => None,
    }
}

impl Step {
    pub(in crate::solver_models::scorpion) fn pack(self) -> Option<u16> {
        let (tag, payload) = pack_payload(self)?;
        Some(u16::from(tag) | (payload << TAG.bits))
    }

    pub(in crate::solver_models::scorpion) fn unpack(mut raw: u16) -> Option<Self> {
        let tag = TAG.take(&mut raw)?;
        let step = unpack_payload(tag, &mut raw)?;
        (raw == 0).then_some(step)
    }
}
