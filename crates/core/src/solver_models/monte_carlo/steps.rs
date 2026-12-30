//! Steps of the Monte Carlo solver model: removing an adjacent matching pair, removing a lone
//! King in Thirteens, or closing gaps and refilling from the stock, plus 16-bit step packing.

use super::grid::{ADJACENT_PAIR_COUNT, ADJACENT_PAIRS, GRID_SIZE, PAIR_INDEX};
use super::position::Position;
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver_models::face::NONE;
use crate::solver_models::search::{MoveSink, StepBuf};
use crate::variant::MonteCarloRules;

const CLOSE_CODE: u16 = 0;
const LONE_CODE_BASE: u16 = 1 + ADJACENT_PAIR_COUNT as u16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Step {
    Close,
    Remove { first: u8, second: u8 },
    RemoveLone { slot: u8 },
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
            Self::RemoveLone { slot } => {
                (usize::from(slot) < GRID_SIZE).then_some(LONE_CODE_BASE + u16::from(slot))
            }
        }
    }

    pub(super) fn unpack(raw: u16) -> Option<Self> {
        if raw == CLOSE_CODE {
            return Some(Self::Close);
        }
        if raw < LONE_CODE_BASE {
            let &(first, second) = ADJACENT_PAIRS.get(usize::from(raw - 1))?;
            return Some(Self::Remove { first, second });
        }
        let slot = u8::try_from(raw - LONE_CODE_BASE).ok()?;
        (usize::from(slot) < GRID_SIZE).then_some(Self::RemoveLone { slot })
    }
}

impl Position {
    /// Every legal move of the engine, without canonical removal-order filtering.
    #[cfg(test)]
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        self.collect_steps(0, out);
    }

    /// Canonical search steps: removals with `first >= self.min_first`, then closing gaps when it
    /// changes the grid.
    pub(super) fn canonical_steps(&self, out: &mut StepBuf<Step>) {
        self.collect_steps(self.min_first, out);
    }

    fn push_lone_kings(&self, cards: &[u8; GRID_SIZE], min_first: u8, out: &mut StepBuf<Step>) {
        if self.rules != MonteCarloRules::Thirteens {
            return;
        }
        for (slot, &card) in cards.iter().enumerate().skip(usize::from(min_first)) {
            if card != NONE && self.removes_alone(self.ranks[usize::from(card)]) {
                out.push(Step::RemoveLone { slot: slot as u8 });
            }
        }
    }

    fn push_pairs(&self, cards: &[u8; GRID_SIZE], min_first: u8, out: &mut StepBuf<Step>) {
        for &(first, second) in &ADJACENT_PAIRS {
            if first < min_first {
                continue;
            }
            let card_a = cards[usize::from(first)];
            let card_b = cards[usize::from(second)];
            if card_a != NONE
                && card_b != NONE
                && self.pairs_match(
                    self.ranks[usize::from(card_a)],
                    self.ranks[usize::from(card_b)],
                )
            {
                out.push(Step::Remove { first, second });
            }
        }
    }

    fn collect_steps(&self, min_first: u8, out: &mut StepBuf<Step>) {
        out.clear();
        let cards = self.slot_cards();
        self.push_lone_kings(&cards, min_first, out);
        self.push_pairs(&cards, min_first, out);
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
            Step::RemoveLone { slot } => {
                sink.emit(|| Move::Remove {
                    first: PileRef::Tableau(slot),
                    second: None,
                });
                self.remove_lone(slot);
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
