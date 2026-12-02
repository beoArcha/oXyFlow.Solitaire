//! The estimate of the work left in a Klondike position (lower is closer to a win).

use super::position::{COLUMNS, DECK, Position, SUITS};
use crate::solver::face::RANKS;

/// One card that is not on its foundation yet.
const PER_CARD_AWAY: u32 = 28;
/// One face-down card, whatever still covers it.
const PER_FACE_DOWN: u32 = 10;
/// One card above a face-down card: the deeper it waits, the more work it takes.
const PER_CARD_ABOVE_FACE_DOWN: u32 = 1;
/// One card above the card each foundation needs next: it has to move before the foundation can.
const PER_CARD_ABOVE_NEXT: u32 = 6;
/// One column with no cards: room for a king or a run, which is progress.
const PER_EMPTY_COLUMN: u32 = 8;
/// One search step already taken, which counts as a little of the work done.
const PER_STEP_TAKEN: u32 = 1;

/// away, down, above_down, above_next, empty, step, talon
fn w(i: usize) -> u32 {
    static W: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    W.get_or_init(|| {
        std::env::var("W")
            .unwrap_or("28,10,1,6,8,1,0,0,0,0,0".into())
            .split(',')
            .map(|v| v.parse().unwrap())
            .collect()
    })[i]
}

impl Position {
    fn face_down_work(&self) -> u32 {
        (0..COLUMNS)
            .map(|column| {
                (0..self.hidden[column]).fold(0, |work, depth| {
                    let above = self.len[column] - 1 - depth;
                    work + w(1)
                        + w(2) * u32::try_from(above).unwrap_or(0)
                })
            })
            .sum()
    }

    /// The cards that lie above the card of each unfinished foundation, in the tableau only: a
    /// card still in the talon is reached by drawing and needs no uncovering.
    fn buried_next_work(&self) -> u32 {
        (0..SUITS)
            .filter(|&suit| self.found[suit] < RANKS)
            .map(|suit| {
                let wanted = u8::try_from(suit).unwrap_or(0) * RANKS + self.found[suit];
                (0..COLUMNS)
                    .find_map(|column| {
                        let cards = &self.cols[column][..self.len[column]];
                        cards.iter().position(|&card| card == wanted).map(|at| {
                            let above = cards.len() - 1 - at;
                            w(3) * u32::try_from(above).unwrap_or(0)
                        })
                    })
                    .unwrap_or(0)
            })
            .sum()
    }

    pub(super) fn work_left(&self) -> u32 {
        let home = u32::from(self.found.iter().sum::<u8>());
        let empty = (0..COLUMNS)
            .filter(|&column| self.len[column] == 0)
            .count();
        let empty = u32::try_from(empty).unwrap_or(0);
        (w(0) * (u32::from(DECK) - home)
            + self.face_down_work()
            + self.buried_next_work())
        .saturating_sub(w(4) * empty)
        + w(6) * u32::try_from(self.talon.len()).unwrap_or(0)
    }

    /// imbalance, blockers, depth penalty, buried kings
    fn extra(&self) -> u32 {
        let low = self.found.iter().copied().min().unwrap_or(0);
        let imbalance: u32 = self
            .found
            .iter()
            .map(|&f| u32::from((f - low).saturating_sub(2)))
            .sum();
        let mut blockers = 0;
        let mut kings = 0;
        for column in 0..COLUMNS {
            let cards = &self.cols[column][..self.len[column]];
            let mut lowest = [u8::MAX; SUITS];
            for (at, &card) in cards.iter().enumerate() {
                let suit = usize::from(card / RANKS);
                let r = card % RANKS;
                if r > lowest[suit] {
                    blockers += 1;
                }
                lowest[suit] = lowest[suit].min(r);
                if r == RANKS - 1 && at > 0 {
                    kings += 1;
                }
            }
        }
        w(7) * imbalance + w(8) * blockers + w(9) * self.depth + w(10) * kings
    }

    pub(super) fn score(&self) -> u32 {
        (self.work_left() + self.extra())
            .saturating_sub(w(5) * self.depth)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::DrawCount;
    use crate::pile::PileRef;
    use crate::solver::tests::{pile, run_of};

    fn position(piles: &[crate::pile::PileSnapshot]) -> Position {
        Position::from_piles(DrawCount::One, piles).unwrap()
    }

    #[test]
    fn a_card_home_removes_work_and_a_face_down_card_adds_it() {
        let piles = vec![
            pile(PileRef::Foundation(0), "", "AC"),
            pile(PileRef::Tableau(0), "", "KS"),
            pile(PileRef::Tableau(1), "9C", "8D"),
        ];
        let with_hidden = position(&piles);
        let open = vec![
            pile(PileRef::Foundation(0), "", "AC"),
            pile(PileRef::Tableau(0), "", "KS"),
            pile(PileRef::Tableau(1), "", "9C 8D"),
        ];
        let open = position(&open);
        assert!(with_hidden.work_left() > open.work_left());
        let home = vec![
            pile(PileRef::Foundation(0), "", "AC 2C"),
            pile(PileRef::Tableau(0), "", "KS"),
            pile(PileRef::Tableau(1), "9C", "8D"),
        ];
        assert!(position(&home).work_left() < with_hidden.work_left());
    }

    #[test]
    fn the_next_foundation_card_costs_more_the_deeper_it_lies() {
        let shallow = vec![
            pile(PileRef::Foundation(0), "", "AC"),
            pile(PileRef::Tableau(0), "", "2C KS"),
        ];
        let deep = vec![
            pile(PileRef::Foundation(0), "", "AC"),
            pile(PileRef::Tableau(0), "", "2C KH QS"),
        ];
        assert!(position(&deep).work_left() > position(&shallow).work_left());
    }

    #[test]
    fn a_won_position_has_no_work_left() {
        let piles: Vec<_> = (0..SUITS)
            .map(|suit| {
                pile(
                    PileRef::Foundation(u8::try_from(suit).unwrap()),
                    "",
                    &run_of(['C', 'D', 'H', 'S'][suit], 1),
                )
            })
            .collect();
        assert_eq!(position(&piles).work_left(), 0);
    }
}
















