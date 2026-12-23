//! The deal of the FreeCell family, and which card may start an empty column.

use crate::card::{Card, Rank};
use crate::game::FreeCellRules;
use crate::rules::EmptyColumn;

const CLASSIC_DEEP_COLUMNS: usize = 4;
const CLASSIC_DEEP_SIZE: usize = 7;
const CLASSIC_SHALLOW_SIZE: usize = 6;
const EIGHT_OFF_COLUMN_SIZE: usize = 6;
const SEAHAVEN_COLUMN_SIZE: usize = 5;

const NO_FILLED_CELLS: &[usize] = &[];
/// First four of the eight cells start filled in Eight Off.
const EIGHT_OFF_FILLED_CELLS: &[usize] = &[0, 1, 2, 3];
/// Middle two of the four cells start filled in Seahaven Towers.
const SEAHAVEN_FILLED_CELLS: &[usize] = &[1, 2];

impl FreeCellRules {
    /// Whether `card` may start an empty column.
    pub(crate) const fn accepts_on_empty(self, card: Card) -> bool {
        match self.empty_column() {
            EmptyColumn::Any => true,
            EmptyColumn::KingOnly => matches!(card.rank, Rank::King),
        }
    }

    /// Indices of the cells that receive one card at the deal.
    pub(crate) const fn filled_cells(self) -> &'static [usize] {
        match self {
            Self::Classic | Self::BakersGame => NO_FILLED_CELLS,
            Self::EightOff => EIGHT_OFF_FILLED_CELLS,
            Self::SeahavenTowers => SEAHAVEN_FILLED_CELLS,
        }
    }

    /// Cards dealt into tableau `column` at the start.
    pub(crate) const fn column_size(self, column: usize) -> usize {
        match self {
            Self::Classic | Self::BakersGame => {
                if column < CLASSIC_DEEP_COLUMNS {
                    CLASSIC_DEEP_SIZE
                } else {
                    CLASSIC_SHALLOW_SIZE
                }
            }
            Self::EightOff => EIGHT_OFF_COLUMN_SIZE,
            Self::SeahavenTowers => SEAHAVEN_COLUMN_SIZE,
        }
    }
}
