//! The steps of a TriPeaks position: the stock turn and the play of every free peak card that is
//! adjacent to the waste top, plays first.

use super::position::{COVERS, PLACES, Position};
use crate::games::tripeaks::POSITIONS;
use crate::rules::{RankWrap, rank_plays_onto};
use crate::solver::search::StepBuf;

/// Maximum row index in [`PLACES`] (4 rows, 0..=3).
const MAX_ROW: u8 = 3;
/// Bit shifts packing `(next_plays, uncovers, row)` losslessly into a `u32` score.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Step {
    Draw,
    Play(u8),
}

const CODE_DRAW: u16 = 0;

const _: () = {
    assert!(POSITIONS < u16::MAX as usize);
    assert!(POSITIONS <= u8::MAX as usize);
};

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        match self {
            Self::Draw => Some(CODE_DRAW),
            Self::Play(at) => (usize::from(at) < POSITIONS).then_some(1 + u16::from(at)),
        }
    }

    pub(super) fn unpack(raw: u16) -> Option<Self> {
        if raw == CODE_DRAW {
            return Some(Self::Draw);
        }
        let at = usize::from(raw - 1);
        (at < POSITIONS)
            .then(|| u8::try_from(at).ok().map(Self::Play))
            .flatten()
    }
}

impl Position {
    /// Every legal move: the stock turn, then each playable peak card.
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        if self.can_draw() {
            out.push(Step::Draw);
        }
        out.extend(
            (0..POSITIONS)
                .filter(|&at| self.can_play(at))
                .map(|at| Step::Play(u8::try_from(at).unwrap_or(0))),
        );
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
                    && rank_plays_onto(self.ranks[other], played, RankWrap::Wrap)
            })
            .count();
        let row = PLACES[at].0;
        (next_plays, uncovers, row)
    }

    fn score_step(&self, step: Step) -> u32 {
        match step {
            Step::Draw => pack_score(None),
            Step::Play(at) => pack_score(Some(self.score(usize::from(at)))),
        }
    }

    /// The steps worth searching, best first: plays by [`Position::score`], the stock turn last.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        self.direct(out);
        out.sort_desc_by_score(|step| self.score_step(step));
    }
}

#[cfg(test)]
mod tests {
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
