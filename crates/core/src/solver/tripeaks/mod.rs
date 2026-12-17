//! TriPeaks for the solver. A position is the 28-bit mask of remaining peak cards, the stock
//! size, and the rank of the waste top. Every play and the stock turn are steps, plays first;
//! a rank-group count proves dead positions without losing completeness.

mod position;
#[cfg(test)]
mod tests;

pub(in crate::solver) use crate::solver::waste::Step;
pub(in crate::solver) use position::Position;

use crate::game::GameOptions;
use crate::games::tripeaks::POSITIONS;
use crate::pile::PileRef;
use crate::rules::rank_plays_onto;
use crate::solver::recipe::{FromStart, Start};
use crate::solver::search::StepBuf;
use crate::solver::waste::{collect_direct, order_steps, waste_model};
use position::{COVERS, PLACES};

/// Bit shifts packing `(next_plays, uncovers, row)` losslessly into a `u32` score.
const MAX_ROW: u8 = 3;
const UNCOVERS_SHIFT: u32 = 4;
const NEXT_PLAYS_SHIFT: u32 = 10;

const _: () = {
    assert!((MAX_ROW as usize) < (1 << UNCOVERS_SHIFT));
    assert!(POSITIONS < (1 << (NEXT_PLAYS_SHIFT - UNCOVERS_SHIFT)));
    assert!(POSITIONS < (1 << (u32::BITS - NEXT_PLAYS_SHIFT)));
};

fn pack_score(score: Option<(usize, usize, u8)>) -> u32 {
    match score {
        None => 0,
        Some((next_plays, uncovers, row)) => {
            1 + ((u32::try_from(next_plays).unwrap_or(0) << NEXT_PLAYS_SHIFT)
                | (u32::try_from(uncovers).unwrap_or(0) << UNCOVERS_SHIFT)
                | u32::from(row))
        }
    }
}

impl Position {
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        collect_direct(self.can_draw(), POSITIONS, |at| self.can_play(at), out);
    }

    fn score(&self, at: usize) -> (usize, usize, u8) {
        let played = self.ranks[at];
        let next_mask = self.mask & !(1 << at);
        let uncovers = (0..POSITIONS)
            .filter(|&p| {
                self.mask & (1 << p) != 0
                    && self.mask & COVERS[p] != 0
                    && next_mask & COVERS[p] == 0
            })
            .count();
        let next_plays = (0..POSITIONS)
            .filter(|&other| {
                Position::is_free_under(next_mask, other)
                    && rank_plays_onto(self.ranks[other], played, self.wrap)
            })
            .count();
        (next_plays, uncovers, PLACES[at].0)
    }

    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        order_steps(
            out,
            |buf| self.direct(buf),
            |at| pack_score(Some(self.score(at))),
        );
    }
}

fn peak(at: u8) -> PileRef {
    let (row, index) = PLACES[usize::from(at)];
    PileRef::Pyramid { row, index }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        Self::from_piles_with(start.piles, start.options)
    }
}

fn covers(options: GameOptions) -> bool {
    GameOptions {
        tripeaks_no_wrap: false,
        ..options
    }
    .is_default()
}

waste_model!(u64, POSITIONS, peak);

#[cfg(test)]
mod step_tests {
    use super::{MAX_ROW, PLACES, pack_score};
    use crate::games::tripeaks::POSITIONS;

    #[test]
    fn packed_score_preserves_tuple_order_on_full_range() {
        assert!(PLACES.iter().all(|&(row, _)| row <= MAX_ROW));
        let mut prev = None;
        for case in std::iter::once(None).chain((0..=POSITIONS).flat_map(|next_plays| {
            (0..=POSITIONS).flat_map(move |uncovers| {
                (0..=MAX_ROW).map(move |row| Some((next_plays, uncovers, row)))
            })
        })) {
            let packed = pack_score(case);
            if let Some((prev_case, prev_packed)) = prev {
                assert!(prev_case < case);
                assert!(
                    prev_packed < packed,
                    "{prev_case:?} ({prev_packed}) vs {case:?} ({packed})"
                );
            }
            prev = Some((case, packed));
        }
    }
}
