//! Steps, 16-bit step packing, and 28-bit `StateCodec` layout for Nestor.

use super::position::{COLUMNS, FREE_CARDS, HEIGHT_BITS, KEY_BITS, PLACES, Position};
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver_models::recipe::{FromStart, Start};
use crate::solver_models::search::{MoveSink, StateCodec, StepBuf};
use crate::variant::Variant;

const PLACE_SHIFT: u32 = 4;
const PLACE_MASK: u16 = (1 << PLACE_SHIFT) - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) struct Step {
    pub(super) first: u8,
    pub(super) second: u8,
}

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        let valid = self.first < self.second && usize::from(self.second) < PLACES;
        valid.then_some((u16::from(self.first) << PLACE_SHIFT) | u16::from(self.second))
    }

    pub(super) fn unpack(raw: u16) -> Option<Self> {
        if raw >> (2 * PLACE_SHIFT) != 0 {
            return None;
        }
        let first = (raw >> PLACE_SHIFT) as u8;
        let second = (raw & PLACE_MASK) as u8;
        (first < second && usize::from(second) < PLACES).then_some(Self { first, second })
    }
}

fn pile_of(place: u8) -> PileRef {
    if usize::from(place) < COLUMNS {
        PileRef::Tableau(place)
    } else {
        PileRef::Cell(place - COLUMNS as u8)
    }
}

impl Position {
    /// Every legal pair of distinct available same-rank cards, in canonical `(first < second)`
    /// order (`Tableau(0..8)` then `Cell(0..4)`).
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        out.clear();
        for first in 0..PLACES as u8 {
            let Some(rank_a) = self.top_rank(first) else {
                continue;
            };
            for second in (first + 1)..PLACES as u8 {
                if self.top_rank(second) == Some(rank_a) {
                    out.push(Step { first, second });
                }
            }
        }
    }

    #[inline]
    pub(super) fn play_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        sink.emit(|| Move::Remove {
            first: pile_of(step.first),
            second: Some(pile_of(step.second)),
        });
        self.take_place(step.first);
        self.take_place(step.second);
    }

    #[cfg(test)]
    pub(super) fn engine_move(&self, step: Step) -> Move {
        let mut moves = Vec::new();
        self.clone().play_with(step, &mut moves);
        moves.pop().unwrap()
    }
}

pub(super) struct Layout {
    root: Position,
}

impl Layout {
    pub(super) fn of(root: &Position) -> Option<Self> {
        Some(Self { root: root.clone() })
    }
}

impl StateCodec<Position> for Layout {
    type Code = u32;

    fn encode(&self, position: &Position) -> Option<u32> {
        Some(position.key())
    }

    fn decode(&self, code: &u32) -> Option<Position> {
        let code = *code;
        if code >> KEY_BITS != 0 {
            return None;
        }
        let free_mask = (code & ((1u32 << FREE_CARDS) - 1)) as u8;
        if free_mask & !self.root.free_mask != 0 {
            return None;
        }
        let mut rem = code >> FREE_CARDS;
        let mut heights = [0u8; COLUMNS];
        for col in (0..COLUMNS).rev() {
            let h = (rem & ((1u32 << HEIGHT_BITS) - 1)) as u8;
            if h > self.root.heights[col] {
                return None;
            }
            heights[col] = h;
            rem >>= HEIGHT_BITS;
        }
        Some(Position {
            columns: self.root.columns,
            heights,
            free: self.root.free,
            free_mask,
        })
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        let Variant::Nestor = start.variant else {
            return None;
        };
        if !start.options.is_default() {
            return None;
        }
        Self::from_piles(start.piles)
    }
}
