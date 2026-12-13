//! Per-game rule options (`GameOptions`) and their value enums (P6-06, T-53).

use serde::{Deserialize, Serialize};

use super::{
    DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant, YukonRules,
};

/// Number of free cells in FreeCell and Baker's Game (P7-10, T-53, T-70).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FreeCellCells {
    One,
    Two,
    Three,
    #[default]
    Four,
}

impl FreeCellCells {
    /// Every supported cell count, from fewest to most.
    pub const ALL: [FreeCellCells; 4] = [
        FreeCellCells::One,
        FreeCellCells::Two,
        FreeCellCells::Three,
        FreeCellCells::Four,
    ];

    /// Number of free cells in this configuration.
    pub const fn count(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }

    /// Reads a cell count in `1..=4`.
    pub const fn from_count(count: usize) -> Option<Self> {
        match count {
            1 => Some(Self::One),
            2 => Some(Self::Two),
            3 => Some(Self::Three),
            4 => Some(Self::Four),
            _ => None,
        }
    }
}

/// Passes through the stock allowed in Klondike (first traversal plus recycles).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StockPasses {
    #[default]
    Unlimited,
    Three,
    One,
}

/// Per-game rule options (`Default` keeps every rule as today). Each game reads only the fields
/// that belong to it; missing JSON/TOML fields fall back to their defaults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct GameOptions {
    /// Klondike: passes through the stock (`Unlimited`, `Three`, `One`).
    pub klondike_passes: StockPasses,
    /// Klondike: whether any card (or run) may go onto an empty column instead of a king only.
    pub klondike_any_empty: bool,
    /// Spider: whether a row may be dealt from the stock while a column is empty.
    pub spider_deal_empty: bool,
    /// Golf: whether a king and an ace are adjacent (wrap-around).
    pub golf_wrap: bool,
    /// Golf: whether a king on top of the waste ends the chain (nothing may be played onto a king).
    pub golf_king_stops: bool,
    /// TriPeaks: whether a king and an ace are not adjacent (`true`); the default has them adjacent.
    pub tripeaks_no_wrap: bool,
    /// FreeCell family: how many free cells are on the table (`One`..=`Four`, default `Four`).
    pub freecell_cells: FreeCellCells,
}

impl GameOptions {
    /// The default rules (every option as today).
    pub const DEFAULT: Self = Self {
        klondike_passes: StockPasses::Unlimited,
        klondike_any_empty: false,
        spider_deal_empty: false,
        golf_wrap: false,
        golf_king_stops: false,
        tripeaks_no_wrap: false,
        freecell_cells: FreeCellCells::Four,
    };

    /// Keeps only the options that apply to `variant`; resets every other field to its default.
    pub const fn for_variant(self, variant: Variant) -> Self {
        match variant {
            Variant::Klondike(DrawCount::One | DrawCount::Three) => Self {
                klondike_passes: self.klondike_passes,
                klondike_any_empty: self.klondike_any_empty,
                ..Self::DEFAULT
            },
            Variant::Spider(SuitCount::One | SuitCount::Two | SuitCount::Four) => Self {
                spider_deal_empty: self.spider_deal_empty,
                ..Self::DEFAULT
            },
            Variant::FreeCell(FreeCellRules::Classic | FreeCellRules::BakersGame) => Self {
                freecell_cells: self.freecell_cells,
                ..Self::DEFAULT
            },
            Variant::FreeCell(FreeCellRules::EightOff | FreeCellRules::SeahavenTowers) => {
                Self::DEFAULT
            }
            Variant::Golf => Self {
                golf_wrap: self.golf_wrap,
                golf_king_stops: self.golf_king_stops,
                ..Self::DEFAULT
            },
            Variant::TriPeaks => Self {
                tripeaks_no_wrap: self.tripeaks_no_wrap,
                ..Self::DEFAULT
            },
            Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic)
            | Variant::Yukon(
                YukonRules::Classic
                | YukonRules::Russian
                | YukonRules::Alaska
                | YukonRules::Moosehide
                | YukonRules::Australian,
            )
            | Variant::Scorpion(
                ScorpionRules::Classic | ScorpionRules::Wasp | ScorpionRules::ThreeBlindMice,
            ) => Self::DEFAULT,
        }
    }

    /// Whether every field equals the default rules.
    pub fn is_default(self) -> bool {
        self == Self::DEFAULT
    }

    /// Whether every option that applies to `variant` equals the default rules.
    pub fn is_default_for(self, variant: Variant) -> bool {
        self.for_variant(variant).is_default()
    }
}
