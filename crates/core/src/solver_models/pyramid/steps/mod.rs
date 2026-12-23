//! The steps of a Pyramid position: the stock move and every removal of a king or of a pair of
//! available cards that sum to 13, ordered by how many cards the removal frees.

mod collect;

use super::position::{POSITIONS, Slot};
use crate::solver_models::search::Field;

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Step {
    /// Draw a card to the waste or recycle the waste.
    Draw,
    /// Remove a lone king (`second` is `None`) or a pair.
    Remove { first: Slot, second: Option<Slot> },
}

const TAG: Field = Field::below(2);
const TAG_DRAW: u8 = 0;
const TAG_REMOVE: u8 = 1;
const SLOT_STOCK: u8 = 0;
const SLOT_WASTE: u8 = 1;
const SLOT_PYRAMID_BASE: u8 = 2;

/// A slot, or for the second one 0 for none and else the slot plus 1.
const SLOT: Field = Field::below(POSITIONS + SLOT_PYRAMID_BASE as usize + 1);

const _: () = assert!(TAG.bits + 2 * SLOT.bits <= u16::BITS);

fn pack_slot(slot: Slot) -> Option<u8> {
    match slot {
        Slot::Stock => Some(SLOT_STOCK),
        Slot::Waste => Some(SLOT_WASTE),
        Slot::Pyramid(at) => (usize::from(at) < POSITIONS).then_some(SLOT_PYRAMID_BASE + at),
    }
}

fn unpack_slot(code: u8) -> Option<Slot> {
    match code {
        SLOT_STOCK => Some(Slot::Stock),
        SLOT_WASTE => Some(Slot::Waste),
        c if usize::from(c) < POSITIONS + usize::from(SLOT_PYRAMID_BASE) => {
            Some(Slot::Pyramid(c - SLOT_PYRAMID_BASE))
        }
        _ => None,
    }
}

fn pack_remove(first: Slot, second: Option<Slot>) -> Option<u16> {
    let first = u16::from(pack_slot(first)?);
    let second = match second {
        None => 0,
        Some(slot) => u16::from(pack_slot(slot)?) + 1,
    };
    let payload = first | (second << SLOT.bits);
    Some(u16::from(TAG_REMOVE) | (payload << TAG.bits))
}

fn unpack_remove(mut raw: u16) -> Option<Step> {
    let first = unpack_slot(SLOT.take(&mut raw)?)?;
    let second = match SLOT.take(&mut raw)?.checked_sub(1) {
        None => None,
        Some(code) => Some(unpack_slot(code)?),
    };
    (raw == 0).then_some(Step::Remove { first, second })
}

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        match self {
            Self::Draw => Some(u16::from(TAG_DRAW)),
            Self::Remove { first, second } => pack_remove(first, second),
        }
    }

    pub(super) fn unpack(mut raw: u16) -> Option<Self> {
        match TAG.take(&mut raw)? {
            TAG_DRAW => (raw == 0).then_some(Self::Draw),
            TAG_REMOVE => unpack_remove(raw),
            _ => None,
        }
    }
}
