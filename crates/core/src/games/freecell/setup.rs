//! Rule parameters of the FreeCell family: columns, cells, initial cell fill and empty-column
//! acceptance.

use crate::card::{Card, Rank};
use crate::game::{FreeCellCells, FreeCellRules, GameOptions};
use crate::rules::{BuildRule, EmptyColumn};

pub(crate) const CLASSIC_COLUMNS: usize = 8;
const SEAHAVEN_COLUMNS: usize = 10;
const EIGHT_OFF_CELLS: usize = 8;
const SEAHAVEN_CELLS: usize = 4;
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
    /// Building rule of this variant on non-empty columns.
    pub(crate) const fn build(self) -> BuildRule {
        match self {
            Self::Classic => BuildRule::DownAlternating,
            Self::BakersGame | Self::EightOff | Self::SeahavenTowers => BuildRule::DownSameSuit,
        }
    }

    /// Number of tableau columns on the table.
    pub(crate) const fn column_count(self) -> usize {
        match self {
            Self::Classic | Self::BakersGame | Self::EightOff => CLASSIC_COLUMNS,
            Self::SeahavenTowers => SEAHAVEN_COLUMNS,
        }
    }

    /// Number of free cells on the table under `options`.
    pub(crate) const fn cell_count(self, options: GameOptions) -> usize {
        match self {
            Self::Classic | Self::BakersGame => options.freecell_cells.count(),
            Self::EightOff => EIGHT_OFF_CELLS,
            Self::SeahavenTowers => SEAHAVEN_CELLS,
        }
    }

    /// Whether a table of `count` free cells can belong to this game.
    pub(crate) fn takes_cell_count(self, count: usize) -> bool {
        match self {
            Self::Classic | Self::BakersGame => FreeCellCells::from_count(count).is_some(),
            Self::EightOff | Self::SeahavenTowers => count == self.cell_count(GameOptions::DEFAULT),
        }
    }

    /// What may be placed onto an empty tableau column.
    pub(crate) const fn empty_column(self) -> EmptyColumn {
        match self {
            Self::Classic | Self::BakersGame => EmptyColumn::Any,
            Self::EightOff | Self::SeahavenTowers => EmptyColumn::KingOnly,
        }
    }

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
