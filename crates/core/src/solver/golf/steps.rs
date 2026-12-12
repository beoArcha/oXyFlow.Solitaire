//! The steps of a Golf position: the stock turn and the play of every column top that is adjacent
//! to the waste top, plays first.

use super::position::Position;
use crate::games::golf::{COLUMN_CARDS, COLUMNS};
use crate::rules::{RankWrap, rank_plays_onto};
use crate::solver::search::StepBuf;

/// Bit shift separating `next_plays` (0..=COLUMNS) from `height` (0..=COLUMN_CARDS) in the packed
/// `u32` score so order matches `Option<(usize, usize)>`.
const HEIGHT_SHIFT: u32 = 4;

const _: () = {
    assert!(COLUMNS < (1 << HEIGHT_SHIFT));
    assert!(COLUMN_CARDS < (1 << HEIGHT_SHIFT));
};

fn pack_score(score: Option<(usize, usize)>) -> u32 {
    match score {
        None => 0,
        Some((next_plays, height)) => {
            1 + ((u32::try_from(next_plays).unwrap_or(0) << HEIGHT_SHIFT)
                | u32::try_from(height).unwrap_or(0))
        }
    }
}

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Step {
    /// Turn the top stock card onto the waste.
    Draw,
    /// Play the top card of a column onto the waste.
    Play(u8),
}

const CODE_DRAW: u16 = 0;

const _: () = {
    assert!(COLUMNS < u16::MAX as usize);
    assert!(COLUMNS <= u8::MAX as usize);
};

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        match self {
            Self::Draw => Some(CODE_DRAW),
            Self::Play(column) => (usize::from(column) < COLUMNS).then_some(1 + u16::from(column)),
        }
    }

    pub(super) fn unpack(raw: u16) -> Option<Self> {
        if raw == CODE_DRAW {
            return Some(Self::Draw);
        }
        let column = usize::from(raw - 1);
        (column < COLUMNS)
            .then(|| u8::try_from(column).ok().map(Self::Play))
            .flatten()
    }
}

impl Position {
    /// Every legal move: the stock turn, then each column play.
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        if self.can_draw() {
            out.push(Step::Draw);
        }
        out.extend(
            (0..COLUMNS)
                .filter(|&column| self.can_play(column))
                .filter_map(|column| u8::try_from(column).ok().map(Step::Play)),
        );
    }

    /// How promising playing `column` is: the number of column tops, once its top card has left,
    /// that are adjacent to that card (what the new waste top lets us play next), then the cards
    /// still in the column.
    fn score(&self, column: usize) -> (usize, usize) {
        let Some(played) = self.top(column) else {
            return (0, 0);
        };
        let next_plays = (0..COLUMNS)
            .filter_map(|other| {
                let top = if other == column {
                    self.below(other)
                } else {
                    self.top(other)
                };
                top.filter(|&top| rank_plays_onto(top, played, RankWrap::NoWrap))
            })
            .count();
        (next_plays, self.height(column))
    }

    fn score_step(&self, step: Step) -> u32 {
        match step {
            Step::Draw => pack_score(None),
            Step::Play(column) => pack_score(Some(self.score(usize::from(column)))),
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
    use super::pack_score;
    use crate::games::golf::{COLUMN_CARDS, COLUMNS};

    #[test]
    fn packed_score_preserves_tuple_order_on_full_range() {
        let mut cases = vec![None];
        for next_plays in 0..=COLUMNS {
            for height in 0..=COLUMN_CARDS {
                cases.push(Some((next_plays, height)));
            }
        }
        for &a in &cases {
            for &b in &cases {
                assert_eq!(
                    pack_score(a).cmp(&pack_score(b)),
                    a.cmp(&b),
                    "{a:?} vs {b:?}"
                );
            }
        }
    }
}
