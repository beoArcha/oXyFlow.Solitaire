//! Steps of the Nestor solver model: removing two available cards of one rank, plus 16-bit step
//! packing.

use super::position::{COLUMNS, PLACES, Position};
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver_models::search::{MoveSink, StepBuf};

const PLACE_SHIFT: u32 = 4;
const PLACE_MASK: u16 = (1 << PLACE_SHIFT) - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) struct Step {
    pub(in crate::solver_models) first: u8,
    pub(in crate::solver_models) second: u8,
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
