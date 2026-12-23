//! Work-left estimate for Pyramid Relaxed best-first search (lower is closer to a win).

use super::position::{COVERS, MAX_RELAXED_RECYCLES, POSITIONS, Position};

/// Remaining pyramid card that must still be removed.
const PER_PYRAMID_CARD: u32 = 28;
/// Remaining pyramid card that is still covered by at least one card below it.
const PER_COVERED_CARD: u32 = 10;
/// Pass through the stock already spent in Relaxed.
const PER_RECYCLE_USED: u32 = 48;
/// Card already turned to the waste in the current pass.
const PER_WASTE_CARD: u32 = 2;
/// One search step already taken, balancing depth against remaining work.
pub(super) const PER_STEP_TAKEN: u32 = 12;

impl Position {
    pub(super) fn work_left(&self) -> u32 {
        if self.is_won() {
            return 0;
        }
        let pyramid = self.mask.count_ones();
        let covered = (0..POSITIONS)
            .filter(|&at| self.mask & (1 << at) != 0 && self.mask & COVERS[at] != 0)
            .count();
        let covered = u32::try_from(covered).unwrap_or(0);
        let recycles_used = u32::from(MAX_RELAXED_RECYCLES.saturating_sub(self.recycles_left));
        PER_PYRAMID_CARD * pyramid
            + PER_COVERED_CARD * covered
            + PER_RECYCLE_USED * recycles_used
            + PER_WASTE_CARD * u32::from(self.waste_len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pile::PileRef;
    use crate::solver_models::tests::pile;
    use crate::variant::PyramidRules;

    #[test]
    fn a_won_position_has_zero_work_left() {
        let relaxed = Position::from_piles(
            PyramidRules::Relaxed,
            &[pile(PileRef::Stock, "", "5S 8H")],
            2,
        )
        .unwrap();
        assert_eq!(relaxed.work_left(), 0);
    }

    #[test]
    fn removing_pyramid_cards_and_preserving_recycles_lowers_work_left() {
        let covered = Position::from_piles(
            PyramidRules::Relaxed,
            &[
                pile(PileRef::Pyramid { row: 0, index: 0 }, "", "6S"),
                pile(PileRef::Pyramid { row: 1, index: 0 }, "", "7C"),
                pile(PileRef::Stock, "", "5H 8D"),
            ],
            2,
        )
        .unwrap();
        let uncovered = Position::from_piles(
            PyramidRules::Relaxed,
            &[
                pile(PileRef::Pyramid { row: 0, index: 0 }, "", "6S"),
                pile(PileRef::Stock, "", "5H 8D"),
            ],
            2,
        )
        .unwrap();
        let recycled = Position::from_piles(
            PyramidRules::Relaxed,
            &[
                pile(PileRef::Pyramid { row: 0, index: 0 }, "", "6S"),
                pile(PileRef::Stock, "", "5H 8D"),
            ],
            1,
        )
        .unwrap();
        assert_eq!(covered.work_left(), 66);
        assert_eq!(uncovered.work_left(), 28);
        assert_eq!(recycled.work_left(), 76);
    }
}
