//! What a rule set fixes for its rules and for its solver model alike: how columns build, what an
//! empty column takes, how many piles are on the table, and how many cards a draw turns over.

use super::{
    CanfieldRules, DrawCount, FreeCellCells, FreeCellRules, GameOptions, ScorpionRules, YukonRules,
};
use crate::rules::{BuildRule, EmptyColumn};

const CLASSIC_COLUMNS: usize = 8;
const SEAHAVEN_COLUMNS: usize = 10;
const SEAHAVEN_CELLS: usize = 4;
const EIGHT_OFF_CELLS: usize = 8;

const SCORPION_COLUMNS: usize = 7;
const THREE_BLIND_MICE_COLUMNS: usize = 10;
const THREE_BLIND_MICE_RESERVES: usize = 2;

impl DrawCount {
    /// The number of cards one draw turns over.
    pub(crate) const fn cards(self) -> u8 {
        match self {
            Self::One => 1,
            Self::Three => 3,
        }
    }
}

impl CanfieldRules {
    /// Cards turned over from the stock at once, unless the option for one card is on.
    pub(crate) const DRAW_COUNT: u8 = 3;
}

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
}

impl ScorpionRules {
    /// What may be moved onto an empty column.
    pub(crate) const fn empty_column(self) -> EmptyColumn {
        match self {
            Self::Classic | Self::ThreeBlindMice => EmptyColumn::KingOnly,
            Self::Wasp => EmptyColumn::Any,
        }
    }

    /// Number of tableau columns on the table.
    pub(crate) const fn column_count(self) -> usize {
        match self {
            Self::Classic | Self::Wasp => SCORPION_COLUMNS,
            Self::ThreeBlindMice => THREE_BLIND_MICE_COLUMNS,
        }
    }

    /// Number of reserve cards on the table after the deal.
    pub(crate) const fn reserve_count(self) -> usize {
        match self {
            Self::Classic | Self::Wasp => 0,
            Self::ThreeBlindMice => THREE_BLIND_MICE_RESERVES,
        }
    }

    /// Whether the deal leaves cards in a stock.
    pub(crate) const fn has_stock(self) -> bool {
        match self {
            Self::Classic | Self::Wasp => true,
            Self::ThreeBlindMice => false,
        }
    }
}

impl YukonRules {
    /// The building rule of this rule set.
    pub(crate) const fn build(self) -> BuildRule {
        match self {
            Self::Classic => BuildRule::DownAlternating,
            Self::Russian | Self::Australian => BuildRule::DownSameSuit,
            Self::Alaska => BuildRule::UpOrDownSameSuit,
            Self::Moosehide => BuildRule::DownOtherSuit,
        }
    }
}
