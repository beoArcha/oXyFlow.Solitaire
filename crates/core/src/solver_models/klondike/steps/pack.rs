use super::super::position::{COLUMN_CAPACITY, COLUMNS, SUITS};
use super::{MAX_DRAWS, Step};
use crate::solver_models::board::{pack_down, pack_talon, unpack_down, unpack_talon};
use crate::solver_models::search::{Field, pack_run, unpack_run};

const TAG: Field = Field::below(4);
const TAG_RUN: u8 = 0;
const TAG_UP: u8 = 1;
const TAG_TALON: u8 = 2;
const TAG_DOWN: u8 = 3;
const COLUMN: Field = Field::below(COLUMNS);
const CARDS: Field = Field::below(COLUMN_CAPACITY + 1);
const DRAWS: Field = Field::below(MAX_DRAWS as usize + 1);
/// A column, or [`COLUMNS`] for the foundation.
const DEST: Field = Field::below(COLUMNS + 1);
const SUIT: Field = Field::below(SUITS);

const _: () = {
    assert!(TAG.bits + 2 * COLUMN.bits + CARDS.bits <= u16::BITS);
    assert!(TAG.bits + DRAWS.bits + DEST.bits <= u16::BITS);
    assert!(TAG.bits + SUIT.bits + COLUMN.bits <= u16::BITS);
};

fn unpack_run_step(raw: &mut u16) -> Option<Step> {
    let (from, to, count) = unpack_run((COLUMN, CARDS), raw)?;
    Some(Step::Run { from, to, count })
}

fn unpack_up_step(raw: &mut u16) -> Option<Step> {
    Some(Step::Up {
        from: COLUMN.take(raw)?,
    })
}

fn unpack_talon_step(raw: &mut u16) -> Option<Step> {
    let (draws, to) = unpack_talon(DRAWS, DEST, COLUMNS, raw)?;
    Some(Step::Talon { draws, to })
}

fn unpack_down_step(raw: &mut u16) -> Option<Step> {
    let (suit, to) = unpack_down(SUIT, COLUMN, raw)?;
    Some(Step::Down { suit, to })
}

const UNPACK: [fn(&mut u16) -> Option<Step>; 4] = [
    unpack_run_step,
    unpack_up_step,
    unpack_talon_step,
    unpack_down_step,
];

impl Step {
    fn tag_and_payload(self) -> (u8, Option<u16>) {
        match self {
            Self::Run { from, to, count } => {
                (TAG_RUN, pack_run((COLUMN, CARDS), (from, to, count)))
            }
            Self::Up { from } => (TAG_UP, COLUMN.checked(from)),
            Self::Talon { draws, to } => (TAG_TALON, pack_talon(DRAWS, COLUMNS, COLUMN, draws, to)),
            Self::Down { suit, to } => (TAG_DOWN, pack_down(SUIT, COLUMN, suit, to)),
        }
    }

    pub(in crate::solver_models::klondike) fn pack(self) -> Option<u16> {
        let (tag, payload) = self.tag_and_payload();
        Some(u16::from(tag) | (payload? << TAG.bits))
    }

    pub(in crate::solver_models::klondike) fn unpack(mut raw: u16) -> Option<Self> {
        let tag = TAG.take(&mut raw)?;
        let decode = UNPACK.get(usize::from(tag))?;
        let step = decode(&mut raw)?;
        (raw == 0).then_some(step)
    }
}
