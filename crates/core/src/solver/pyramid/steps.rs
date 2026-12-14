//! The steps of a Pyramid position: the stock move and every removal of a king or of a pair of
//! available cards that sum to 13, ordered by how many cards the removal frees.

use super::position::{COVERS, KING_VALUE, POSITIONS, Position, Slot, TARGET};
use crate::solver::search::{Field, StepBuf};

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Step {
    /// Draw a card to the waste or recycle the waste.
    Draw,
    /// Remove a lone king (`second` is `None`) or a pair.
    Remove { first: Slot, second: Option<Slot> },
}

const MAX_AVAILABLE: usize = POSITIONS + 2;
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

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        match self {
            Self::Draw => Some(u16::from(TAG_DRAW)),
            Self::Remove { first, second } => {
                let first = u16::from(pack_slot(first)?);
                let second = match second {
                    None => 0,
                    Some(slot) => u16::from(pack_slot(slot)?) + 1,
                };
                let payload = first | (second << SLOT.bits);
                Some(u16::from(TAG_REMOVE) | (payload << TAG.bits))
            }
        }
    }

    pub(super) fn unpack(mut raw: u16) -> Option<Self> {
        let step = match TAG.take(&mut raw)? {
            TAG_DRAW => Self::Draw,
            TAG_REMOVE => {
                let first = unpack_slot(SLOT.take(&mut raw)?)?;
                let second = match SLOT.take(&mut raw)?.checked_sub(1) {
                    None => None,
                    Some(code) => Some(unpack_slot(code)?),
                };
                Self::Remove { first, second }
            }
            _ => return None,
        };
        (raw == 0).then_some(step)
    }
}

/// The cards that may leave the table, in the canonical order: stock top, waste top, then the
/// uncovered pyramid cards row by row.
pub(super) struct Available {
    items: [(Slot, u8); MAX_AVAILABLE],
    len: usize,
}

impl Available {
    pub(super) fn items(&self) -> &[(Slot, u8)] {
        &self.items[..self.len]
    }

    fn push(&mut self, slot: Slot, value: u8) {
        self.items[self.len] = (slot, value);
        self.len += 1;
    }
}

impl Position {
    pub(super) fn available(&self) -> Available {
        let mut available = Available {
            items: [(Slot::Stock, 0); MAX_AVAILABLE],
            len: 0,
        };
        let (stock_top, waste_top) = self.talon_tops();
        if let Some(bit) = stock_top {
            available.push(Slot::Stock, self.talon_value(bit));
        }
        if let Some(bit) = waste_top {
            available.push(Slot::Waste, self.talon_value(bit));
        }
        for at in (0..POSITIONS).filter(|&at| self.is_free(at)) {
            available.push(
                Slot::Pyramid(u8::try_from(at).unwrap_or(0)),
                self.values[at],
            );
        }
        available
    }

    /// Every legal move, each pair once in the canonical order.
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        if self.can_draw() {
            out.push(Step::Draw);
        }
        let available = self.available();
        let items = available.items();
        for (i, &(first, a)) in items.iter().enumerate() {
            if a == KING_VALUE {
                out.push(Step::Remove {
                    first,
                    second: None,
                });
            }
            for &(second, b) in &items[i + 1..] {
                if a + b == TARGET {
                    out.push(Step::Remove {
                        first,
                        second: Some(second),
                    });
                }
            }
        }
    }

    /// The pyramid cards that a removal of `slots` would uncover.
    fn uncovered_by(&self, slots: [Option<Slot>; 2]) -> u32 {
        let removed = slots
            .iter()
            .flatten()
            .filter_map(|slot| match slot {
                Slot::Pyramid(at) => Some(1u32 << at),
                _ => None,
            })
            .fold(0, |bits, bit| bits | bit);
        let after = self.mask & !removed;
        let freed = (0..POSITIONS)
            .filter(|&at| self.mask & (1 << at) != 0 && after & (1 << at) != 0)
            .filter(|&at| self.mask & COVERS[at] != 0 && after & COVERS[at] == 0)
            .count();
        u32::try_from(freed).unwrap_or(0)
    }

    fn score_step(&self, step: Step) -> u32 {
        match step {
            Step::Draw => 100,
            Step::Remove { first, second } => {
                let from_pyramid = |slot: Slot| u32::from(matches!(slot, Slot::Pyramid(_)));
                let pyramid_cards = from_pyramid(first) + second.map_or(0, from_pyramid);
                200 * pyramid_cards + 30 * self.uncovered_by([Some(first), second])
            }
        }
    }

    /// The steps worth searching, best first. Nothing is dropped, except in a position where some
    /// pyramid card has no partner left at all.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        if self.is_hopeless() {
            return;
        }
        self.direct(out);
        out.sort_desc_by_score(|step| self.score_step(step));
    }

    /// Whether some value has more cards on the pyramid than the table has partners (cards worth
    /// 13 minus it) in the pyramid, stock and waste together: those cards can never all be removed.
    fn is_hopeless(&self) -> bool {
        let mut pyramid = [0u8; 14];
        let mut table = [0u8; 14];
        for at in (0..POSITIONS).filter(|&at| self.mask & (1 << at) != 0) {
            pyramid[usize::from(self.values[at])] += 1;
            table[usize::from(self.values[at])] += 1;
        }
        for value in self.talon_values() {
            table[usize::from(value)] += 1;
        }
        (1..TARGET).any(|v| pyramid[usize::from(v)] > table[usize::from(TARGET - v)])
    }
}
