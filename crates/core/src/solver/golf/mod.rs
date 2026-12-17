//! Golf for the solver (T-45). A position is just the column heights, the stock size and the rank
//! of the waste top, so the state space is small and the depth-first search often exhausts it:
//! a deal is then proven unwinnable.

#[cfg(test)]
mod exhaustive_tests;
mod position;
#[cfg(test)]
mod tests;

pub(in crate::solver) use crate::solver::waste::Step;
pub(in crate::solver) use position::Position;

use crate::game::GameOptions;
use crate::games::golf::COLUMNS;
use crate::pile::PileRef;
use crate::solver::recipe::{FromStart, Start};
use crate::solver::search::StepBuf;
use crate::solver::waste::{collect_direct, order_steps, waste_model};

/// Bit shift separating `next_plays` (0..=COLUMNS) from `height` (0..=COLUMN_CARDS) in the packed
/// `u32` score so order matches `Option<(usize, usize)>`.
const HEIGHT_SHIFT: u32 = 4;

const _: () = {
    assert!(COLUMNS < (1 << HEIGHT_SHIFT));
    assert!(crate::games::golf::COLUMN_CARDS < (1 << HEIGHT_SHIFT));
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

impl Position {
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        collect_direct(self.can_draw(), COLUMNS, |c| self.can_play(c), out);
    }

    /// How promising playing `column` is: adjacent tops exposed, then cards left in `column`.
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
                top.filter(|&top| self.plays_onto(top, played))
            })
            .count();
        (next_plays, self.height(column))
    }

    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        order_steps(
            out,
            |buf| self.direct(buf),
            |c| pack_score(Some(self.score(c))),
        );
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        Self::from_piles_with(start.piles, start.options)
    }
}

fn covers(options: GameOptions) -> bool {
    GameOptions {
        golf_wrap: false,
        golf_king_stops: false,
        ..options
    }
    .is_default()
}

waste_model!(u32, COLUMNS, PileRef::Tableau);

#[cfg(test)]
mod step_tests {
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
