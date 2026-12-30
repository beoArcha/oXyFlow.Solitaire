//! Steps of the Monte Carlo solver model: removing an adjacent matching pair or closing gaps
//! and refilling from the stock, plus 16-bit step packing.

use super::position::{ADJACENT_PAIR_COUNT, ADJACENT_PAIRS, GRID_SIZE, Position};
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver_models::face::NONE;
use crate::solver_models::search::{MoveSink, StepBuf};

const CLOSE_CODE: u16 = 0;

const fn build_pair_codes() -> [[u8; GRID_SIZE]; GRID_SIZE] {
    let mut table = [[NONE; GRID_SIZE]; GRID_SIZE];
    let mut index = 0;
    while index < ADJACENT_PAIR_COUNT {
        let (first, second) = ADJACENT_PAIRS[index];
        table[first as usize][second as usize] = index as u8;
        index += 1;
    }
    table
}

/// Maps `(first, second)` to its index in [`ADJACENT_PAIRS`], or `NONE` when not an ordered
/// adjacent pair.
const PAIR_INDEX: [[u8; GRID_SIZE]; GRID_SIZE] = build_pair_codes();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Step {
    Close,
    Remove { first: u8, second: u8 },
}

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        match self {
            Self::Close => Some(CLOSE_CODE),
            Self::Remove { first, second } => {
                let index = *PAIR_INDEX
                    .get(usize::from(first))?
                    .get(usize::from(second))?;
                (index != NONE).then_some(u16::from(index) + 1)
            }
        }
    }

    pub(super) fn unpack(raw: u16) -> Option<Self> {
        if raw == CLOSE_CODE {
            return Some(Self::Close);
        }
        let index = usize::from(raw - 1);
        let &(first, second) = ADJACENT_PAIRS.get(index)?;
        Some(Self::Remove { first, second })
    }
}

impl Position {
    /// Every legal move of the engine, without canonical pair-order filtering.
    #[cfg(test)]
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        self.collect_steps(0, out);
    }

    /// Canonical search steps: adjacent matching pairs with `first >= self.min_first`, then
    /// closing gaps when it changes the grid.
    pub(super) fn canonical_steps(&self, out: &mut StepBuf<Step>) {
        self.collect_steps(self.min_first, out);
    }

    fn collect_steps(&self, min_first: u8, out: &mut StepBuf<Step>) {
        out.clear();
        let cards = self.slot_cards();
        for &(first, second) in &ADJACENT_PAIRS {
            if first < min_first {
                continue;
            }
            let card_a = cards[usize::from(first)];
            let card_b = cards[usize::from(second)];
            if card_a != NONE
                && card_b != NONE
                && self.ranks[usize::from(card_a)] == self.ranks[usize::from(card_b)]
            {
                out.push(Step::Remove { first, second });
            }
        }
        if self.can_consolidate() {
            out.push(Step::Close);
        }
    }

    #[inline]
    pub(super) fn play_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Close => {
                sink.emit(|| Move::Stock);
                self.consolidate();
            }
            Step::Remove { first, second } => {
                sink.emit(|| Move::Remove {
                    first: PileRef::Tableau(first),
                    second: Some(PileRef::Tableau(second)),
                });
                self.remove_pair(first, second);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn engine_move(&self, step: Step) -> Move {
        let mut moves = Vec::new();
        self.clone().play_with(step, &mut moves);
        moves.pop().unwrap()
    }
}
