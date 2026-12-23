use super::super::position::{COVERS, KING_VALUE, POSITIONS, Position, Slot, TARGET};
use super::Step;
use crate::solver_models::search::StepBuf;

const MAX_AVAILABLE: usize = POSITIONS + 2;
/// Score of a stock move: behind every removal, ahead of nothing.
const SCORE_DRAW: u32 = 100;
/// Score for each pyramid card a removal takes off the table.
const SCORE_PER_PYRAMID_CARD: u32 = 200;
/// Score for each pyramid card a removal uncovers.
const SCORE_PER_UNCOVERED_CARD: u32 = 30;

/// The cards that may leave the table, in the canonical order: stock top, waste top, then the
/// uncovered pyramid cards row by row.
pub(in crate::solver_models::pyramid) struct Available {
    items: [(Slot, u8); MAX_AVAILABLE],
    len: usize,
}

impl Available {
    pub(in crate::solver_models::pyramid) fn items(&self) -> &[(Slot, u8)] {
        &self.items[..self.len]
    }

    fn push(&mut self, slot: Slot, value: u8) {
        self.items[self.len] = (slot, value);
        self.len += 1;
    }
}

impl Position {
    pub(in crate::solver_models::pyramid) fn available(&self) -> Available {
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
    pub(in crate::solver_models::pyramid) fn direct(&self, out: &mut StepBuf<Step>) {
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
            Step::Draw => SCORE_DRAW,
            Step::Remove { first, second } => {
                let from_pyramid = |slot: Slot| u32::from(matches!(slot, Slot::Pyramid(_)));
                let pyramid_cards = from_pyramid(first) + second.map_or(0, from_pyramid);
                SCORE_PER_PYRAMID_CARD * pyramid_cards
                    + SCORE_PER_UNCOVERED_CARD * self.uncovered_by([Some(first), second])
            }
        }
    }

    /// The steps worth searching, best first. Complete: nothing is dropped.
    pub(in crate::solver_models::pyramid) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        self.direct(out);
        out.sort_desc_by_score(|step| self.score_step(step));
    }
}
