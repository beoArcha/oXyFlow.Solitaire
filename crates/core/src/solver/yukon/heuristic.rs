//! Work-left estimate for Yukon-family best-first search (lower is closer to a win).

use super::position::{COLUMNS, Position};
use crate::solver::board::SUITS;
use crate::solver::face::{RANKS, rank};

const DECK: u32 = 52;
/// One card not on its foundation yet.
const PER_CARD_AWAY: u32 = 28;
/// One face-down card still hidden in a column.
const PER_FACE_DOWN: u32 = 34;
/// One card sitting above the next card an unfinished foundation needs in a column.
const PER_BURIER: u32 = 6;
/// One card sitting above the next needed foundation card in the unrecyclable waste.
const PER_WASTE_BURIER: u32 = 12;
/// One card sitting above a lower-rank card in the same column (distance to `may_finish`).
const PER_BLOCKER: u32 = 2;
/// One adjacent face-up pair that does not descend under the variant's building rule.
const PER_DISORDER: u32 = 10;
/// One non-empty column (clearing a column opens space for kings).
const PER_OCCUPIED_COLUMN: u32 = 14;
/// One card still in the talon (stock or waste) of Australian Patience.
const PER_TALON_CARD: u32 = 8;
/// One card buried in the unrecyclable waste of Australian Patience.
const PER_WASTE_CARD: u32 = 2;
/// Greedy best-first (matching FreeCell): smooth gradient down to `may_finish`.
pub(super) const PER_STEP_TAKEN: u32 = 0;

impl Position {
    fn face_down_work(&self) -> u32 {
        let hidden: u32 = (0..COLUMNS)
            .map(|column| u32::from(self.columns.hidden(column)))
            .sum();
        PER_FACE_DOWN * hidden
    }

    fn burying_work(&self) -> u32 {
        let heights = self.foundations.heights();
        let waste = self.talon.waste();
        (0..SUITS)
            .filter(|&suit| heights[suit] < RANKS)
            .map(|suit| {
                let wanted = u8::try_from(suit).unwrap_or(0) * RANKS + heights[suit];
                if let Some(at) = waste.iter().position(|&card| card == wanted) {
                    let above = waste.len() - 1 - at;
                    return PER_WASTE_BURIER * u32::try_from(above).unwrap_or(0);
                }
                (0..COLUMNS)
                    .find_map(|column| {
                        let cards = self.columns.cards(column);
                        cards.iter().position(|&card| card == wanted).map(|at| {
                            let above = cards.len() - 1 - at;
                            PER_BURIER * u32::try_from(above).unwrap_or(0)
                        })
                    })
                    .unwrap_or(0)
            })
            .sum()
    }

    fn tableau_work(&self) -> u32 {
        (0..COLUMNS)
            .map(|column| {
                let cards = self.columns.cards(column);
                let occupied = u32::from(!cards.is_empty()) * PER_OCCUPIED_COLUMN;
                let mut lowest = u8::MAX;
                let mut blockers = 0_u32;
                for &card in cards {
                    let r = rank(card);
                    if r > lowest {
                        blockers += 1;
                    }
                    lowest = lowest.min(r);
                }
                let breaks = self
                    .columns
                    .face_up(column)
                    .windows(2)
                    .filter(|pair| !(self.fits(pair[0], pair[1]) && rank(pair[0]) > rank(pair[1])))
                    .count();
                occupied
                    + PER_BLOCKER * blockers
                    + PER_DISORDER * u32::try_from(breaks).unwrap_or(0)
            })
            .sum()
    }

    pub(super) fn work_left(&self) -> u32 {
        let home: u32 = self.foundations.heights().into_iter().map(u32::from).sum();
        let waste = u32::try_from(self.talon.waste().len()).unwrap_or(0);
        let talon = waste + u32::try_from(self.talon.stock().len()).unwrap_or(0);
        PER_CARD_AWAY * DECK.saturating_sub(home)
            + self.face_down_work()
            + self.burying_work()
            + self.tableau_work()
            + PER_TALON_CARD * talon
            + PER_WASTE_CARD * waste
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::YukonRules;
    use crate::pile::PileRef;
    use crate::solver::tests::{pile, run_of};

    #[test]
    fn a_won_position_has_zero_work_left() {
        let won: Vec<_> = (0..SUITS as u8)
            .zip("CDHS".chars())
            .map(|(slot, suit)| pile(PileRef::Foundation(slot), "", &run_of(suit, 1)))
            .collect();
        for rules in [
            YukonRules::Classic,
            YukonRules::Russian,
            YukonRules::Alaska,
            YukonRules::Moosehide,
            YukonRules::Australian,
        ] {
            let pos = Position::from_piles(rules, &won).unwrap();
            assert_eq!(pos.work_left(), 0, "{rules:?}");
        }
    }

    #[test]
    fn flipping_hidden_cards_unblocking_columns_and_keeping_waste_shallow_lower_work_left() {
        let hidden = Position::from_piles(
            YukonRules::Classic,
            &[pile(PileRef::Tableau(0), "9C", "8D")],
        )
        .unwrap();
        let revealed = Position::from_piles(
            YukonRules::Classic,
            &[pile(PileRef::Tableau(0), "", "9C 8D")],
        )
        .unwrap();
        assert!(revealed.work_left() < hidden.work_left());

        let blocked = Position::from_piles(
            YukonRules::Australian,
            &[pile(PileRef::Tableau(0), "", "4S 9C")],
        )
        .unwrap();
        let unblocked = Position::from_piles(
            YukonRules::Australian,
            &[pile(PileRef::Tableau(0), "", "5S 4S")],
        )
        .unwrap();
        assert!(unblocked.work_left() < blocked.work_left());

        let deep_waste = Position::from_piles(
            YukonRules::Australian,
            &[
                pile(PileRef::Waste, "", "2C 3C 4C"),
                pile(PileRef::Tableau(0), "", "KS"),
            ],
        )
        .unwrap();
        let shallow_waste = Position::from_piles(
            YukonRules::Australian,
            &[
                pile(PileRef::Stock, "3C 4C", ""),
                pile(PileRef::Waste, "", "2C"),
                pile(PileRef::Tableau(0), "", "KS"),
            ],
        )
        .unwrap();
        assert!(shallow_waste.work_left() < deep_waste.work_left());
    }
}
