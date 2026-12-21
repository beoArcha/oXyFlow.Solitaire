//! Per-game rule options (`GameOptions`) and their value enums.

use serde::{Deserialize, Serialize};

use super::Variant;

/// Number of free cells in FreeCell and Baker's Game.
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
    /// Canfield: whether the stock turns one card at a time instead of three.
    pub canfield_draw_one: bool,
    /// Canfield: whether a top run of a column may move instead of only a whole column.
    pub canfield_partial_move: bool,
    /// La Belle Lucie: whether one buried card may be extracted once after the last redeal.
    pub belle_lucie_merci: bool,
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
        canfield_draw_one: false,
        canfield_partial_move: false,
        belle_lucie_merci: false,
    };

    /// Keeps only the options that apply to `variant`; resets every other field to its default.
    pub fn for_variant(self, variant: Variant) -> Self {
        let mut projected = Self::DEFAULT;
        for opt in variant.rules().options() {
            opt.copy_from(&self, &mut projected);
        }
        projected
    }

    /// Whether every field equals the default rules.
    pub fn is_default(self) -> bool {
        self == Self::DEFAULT
    }

    /// Whether every option that applies to `variant` equals the default rules.
    pub fn is_default_for(self, variant: Variant) -> bool {
        variant
            .rules()
            .options()
            .iter()
            .all(|opt| opt.is_default(&self))
    }
}

/// Stable identifier of a per-game rule option. The interface matches on this enum exhaustively to
/// attach localized labels, descriptions and value texts (`option_ui`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OptionId {
    KlondikePasses,
    KlondikeAnyEmpty,
    SpiderDealEmpty,
    FreeCellCells,
    GolfWrap,
    GolfKingStops,
    TriPeaksNoWrap,
    CanfieldDrawOne,
    CanfieldPartialMove,
    BelleLucieMerci,
}

const BOOL_STRS: &[&str] = &["false", "true"];

/// Allowed serialized values of a rule option, always with the default at index `0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OptionValues {
    /// A JSON/TOML boolean (`false` at index `0`, `true` at index `1`).
    Bool,
    /// A closed list of snake_case JSON/TOML strings, default at index `0`.
    Choices(&'static [&'static str]),
}

impl OptionValues {
    /// Every allowed value in serialized text form, default at index `0`.
    pub const fn as_strs(self) -> &'static [&'static str] {
        match self {
            Self::Bool => BOOL_STRS,
            Self::Choices(values) => values,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Access {
    Bool {
        get: fn(&GameOptions) -> bool,
        set: fn(&mut GameOptions, bool),
    },
    Choice {
        get: fn(&GameOptions) -> usize,
        set: fn(&mut GameOptions, usize) -> bool,
    },
}

/// Full definition of one per-game rule option, owned by the family that reads it.
#[derive(Debug, Clone, Copy)]
pub struct OptionDef {
    pub id: OptionId,
    /// Field name in serialized [`GameOptions`] (for example `"golf_wrap"`).
    pub name: &'static str,
    /// Allowed serialized values, with the default at index `0`.
    pub values: OptionValues,
    access: Access,
}

impl OptionDef {
    /// Defines a boolean option (`false` default at index `0`, `true` at index `1`).
    pub const fn bool(
        id: OptionId,
        name: &'static str,
        get: fn(&GameOptions) -> bool,
        set: fn(&mut GameOptions, bool),
    ) -> Self {
        Self {
            id,
            name,
            values: OptionValues::Bool,
            access: Access::Bool { get, set },
        }
    }

    /// Defines a multi-choice option whose serialized values are `choices` (default first).
    pub const fn choice(
        id: OptionId,
        name: &'static str,
        choices: &'static [&'static str],
        get: fn(&GameOptions) -> usize,
        set: fn(&mut GameOptions, usize) -> bool,
    ) -> Self {
        Self {
            id,
            name,
            values: OptionValues::Choices(choices),
            access: Access::Choice { get, set },
        }
    }

    /// Index of this option's current value in [`OptionDef::values`] (`0` is the default).
    pub fn index(&self, options: &GameOptions) -> usize {
        match self.access {
            Access::Bool { get, .. } => usize::from(get(options)),
            Access::Choice { get, .. } => get(options),
        }
    }

    /// Sets this option to the value at `index` in [`OptionDef::values`]. Returns `false` without
    /// changing `options` when `index` is out of range.
    #[must_use]
    pub fn apply(&self, options: &mut GameOptions, index: usize) -> bool {
        match self.access {
            Access::Bool { set, .. } => match index {
                0 => set(options, false),
                1 => set(options, true),
                _ => return false,
            },
            Access::Choice { set, .. } => {
                return index < self.values.as_strs().len() && set(options, index);
            }
        }
        true
    }

    /// Copies this option's value from `source` into `target`; the setter's answer needs no check because the index is this option's own.
    fn copy_from(&self, source: &GameOptions, target: &mut GameOptions) {
        match self.access {
            Access::Bool { get, set } => set(target, get(source)),
            Access::Choice { get, set } => {
                set(target, get(source));
            }
        }
    }

    /// Whether `options` holds the default value for this option.
    pub fn is_default(&self, options: &GameOptions) -> bool {
        self.index(options) == 0
    }

    /// Serialized text of this option's current value in `options`, or `None` when the getter
    /// returns an index outside [`OptionDef::values`].
    pub fn value_str(&self, options: &GameOptions) -> Option<&'static str> {
        self.values.as_strs().get(self.index(options)).copied()
    }
}
