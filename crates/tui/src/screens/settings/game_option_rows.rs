//! The rows of the game options (P6-06): the value each one shows and one step of change. An option
//! applies to the next game of its variant; every default keeps the rule the game always had.

use oxysol_core::{FreeCellCells, GameOptions, StockPasses};

use super::change::cycle;
use super::options::Step;
use crate::i18n::t;

const PASSES: [StockPasses; 3] = [StockPasses::Unlimited, StockPasses::Three, StockPasses::One];
const CELLS: [FreeCellCells; 4] = [
    FreeCellCells::Four,
    FreeCellCells::Three,
    FreeCellCells::Two,
    FreeCellCells::One,
];

/// A game-rule option row in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameOptionField {
    KlondikePasses,
    KlondikeEmptyColumn,
    SpiderDeal,
    FreeCellCells,
    GolfWrap,
    GolfKingStops,
    TriPeaksWrap,
}

impl GameOptionField {
    /// Every game option row, in Gameplay tab order.
    #[cfg(test)]
    pub const ALL: [Self; 7] = [
        Self::KlondikePasses,
        Self::KlondikeEmptyColumn,
        Self::SpiderDeal,
        Self::FreeCellCells,
        Self::GolfWrap,
        Self::GolfKingStops,
        Self::TriPeaksWrap,
    ];

    /// Localization key of the row label.
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::KlondikePasses => "settings.row.klondike_passes",
            Self::KlondikeEmptyColumn => "settings.row.klondike_empty_column",
            Self::SpiderDeal => "settings.row.spider_deal",
            Self::FreeCellCells => "settings.row.freecell_cells",
            Self::GolfWrap => "settings.row.golf_wrap",
            Self::GolfKingStops => "settings.row.golf_king_stops",
            Self::TriPeaksWrap => "settings.row.tripeaks_wrap",
        }
    }

    /// Localization key of the row description.
    pub const fn description_key(self) -> &'static str {
        match self {
            Self::KlondikePasses => "settings.desc.klondike_passes",
            Self::KlondikeEmptyColumn => "settings.desc.klondike_empty_column",
            Self::SpiderDeal => "settings.desc.spider_deal",
            Self::FreeCellCells => "settings.desc.freecell_cells",
            Self::GolfWrap => "settings.desc.golf_wrap",
            Self::GolfKingStops => "settings.desc.golf_king_stops",
            Self::TriPeaksWrap => "settings.desc.tripeaks_wrap",
        }
    }

    /// Columns the row's label is indented.
    pub const fn indent(self) -> usize {
        match self {
            Self::KlondikePasses
            | Self::KlondikeEmptyColumn
            | Self::SpiderDeal
            | Self::FreeCellCells
            | Self::GolfWrap
            | Self::GolfKingStops
            | Self::TriPeaksWrap => 0,
        }
    }

    /// The value shown for this game option row.
    pub fn value(self, options: GameOptions) -> String {
        let key = match self {
            Self::KlondikePasses => passes_key(options.klondike_passes),
            Self::FreeCellCells => cells_key(options.freecell_cells),
            Self::KlondikeEmptyColumn => choice(
                options.klondike_any_empty,
                "settings.game_option.king_only",
                "settings.game_option.any_card",
            ),
            Self::SpiderDeal => choice(
                options.spider_deal_empty,
                "settings.game_option.columns_filled",
                "settings.game_option.any_time",
            ),
            Self::GolfWrap => choice(
                options.golf_wrap,
                "settings.game_option.not_adjacent",
                "settings.game_option.adjacent",
            ),
            Self::GolfKingStops => choice(
                options.golf_king_stops,
                "settings.game_option.queen_follows",
                "settings.game_option.nothing_follows",
            ),
            Self::TriPeaksWrap => choice(
                options.tripeaks_no_wrap,
                "settings.game_option.adjacent",
                "settings.game_option.not_adjacent",
            ),
        };
        t(key).into_owned()
    }

    /// `options` after one step on this row.
    pub fn changed(self, options: GameOptions, step: Step) -> GameOptions {
        let mut next = options;
        match self {
            Self::KlondikePasses => {
                next.klondike_passes = cycle(&PASSES, options.klondike_passes, step);
            }
            Self::FreeCellCells => {
                next.freecell_cells = cycle(&CELLS, options.freecell_cells, step);
            }
            Self::KlondikeEmptyColumn => next.klondike_any_empty = !options.klondike_any_empty,
            Self::SpiderDeal => next.spider_deal_empty = !options.spider_deal_empty,
            Self::GolfWrap => next.golf_wrap = !options.golf_wrap,
            Self::GolfKingStops => next.golf_king_stops = !options.golf_king_stops,
            Self::TriPeaksWrap => next.tripeaks_no_wrap = !options.tripeaks_no_wrap,
        }
        next
    }
}

const fn choice(on: bool, off_key: &'static str, on_key: &'static str) -> &'static str {
    if on { on_key } else { off_key }
}

const fn passes_key(passes: StockPasses) -> &'static str {
    match passes {
        StockPasses::Unlimited => "settings.game_option.passes_unlimited",
        StockPasses::Three => "settings.game_option.passes_three",
        StockPasses::One => "settings.game_option.passes_one",
    }
}

const fn cells_key(cells: FreeCellCells) -> &'static str {
    match cells {
        FreeCellCells::One => "settings.game_option.cells_one",
        FreeCellCells::Two => "settings.game_option.cells_two",
        FreeCellCells::Three => "settings.game_option.cells_three",
        FreeCellCells::Four => "settings.game_option.cells_four",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn switch_of(field: GameOptionField, options: GameOptions) -> Option<bool> {
        match field {
            GameOptionField::KlondikeEmptyColumn => Some(options.klondike_any_empty),
            GameOptionField::SpiderDeal => Some(options.spider_deal_empty),
            GameOptionField::GolfWrap => Some(options.golf_wrap),
            GameOptionField::GolfKingStops => Some(options.golf_king_stops),
            GameOptionField::TriPeaksWrap => Some(options.tripeaks_no_wrap),
            GameOptionField::KlondikePasses | GameOptionField::FreeCellCells => None,
        }
    }

    #[test]
    fn passes_cycle_both_ways_through_unlimited_three_and_one() {
        let mut options = GameOptions::DEFAULT;
        let mut seen = Vec::new();
        for _ in 0..3 {
            options = GameOptionField::KlondikePasses.changed(options, Step::Next);
            seen.push(options.klondike_passes);
        }
        assert_eq!(
            seen,
            [StockPasses::Three, StockPasses::One, StockPasses::Unlimited]
        );
        let back = GameOptionField::KlondikePasses.changed(GameOptions::DEFAULT, Step::Previous);
        assert_eq!(back.klondike_passes, StockPasses::One);
    }

    #[test]
    fn freecell_cells_cycle_both_ways_through_four_to_one() {
        let mut options = GameOptions::DEFAULT;
        let mut seen = Vec::new();
        for _ in 0..4 {
            options = GameOptionField::FreeCellCells.changed(options, Step::Next);
            seen.push(options.freecell_cells);
        }
        assert_eq!(
            seen,
            [
                FreeCellCells::Three,
                FreeCellCells::Two,
                FreeCellCells::One,
                FreeCellCells::Four,
            ]
        );
        let back = GameOptionField::FreeCellCells.changed(GameOptions::DEFAULT, Step::Previous);
        assert_eq!(back.freecell_cells, FreeCellCells::One);
    }

    #[test]
    fn every_switch_row_changes_only_its_own_option_and_back() {
        let switches: Vec<GameOptionField> = GameOptionField::ALL
            .into_iter()
            .filter(|field| switch_of(*field, GameOptions::DEFAULT).is_some())
            .collect();
        for field in switches.iter().copied() {
            let once = field.changed(GameOptions::DEFAULT, Step::Next);
            assert_eq!(switch_of(field, once), Some(true), "{field:?}");
            let others_default = switches
                .iter()
                .copied()
                .filter(|other| *other != field)
                .all(|other| switch_of(other, once) == Some(false));
            assert!(others_default, "{field:?}");
            assert_eq!(
                field.changed(once, Step::Previous),
                GameOptions::DEFAULT,
                "{field:?}"
            );
        }
    }

    #[test]
    fn the_default_and_the_changed_value_read_differently() {
        for field in GameOptionField::ALL {
            let changed_value = field.value(field.changed(GameOptions::DEFAULT, Step::Next));
            assert_ne!(
                field.value(GameOptions::DEFAULT),
                changed_value,
                "{field:?}"
            );
        }
    }

    #[test]
    fn every_game_option_steps_both_ways_and_has_its_own_keys() {
        use std::collections::HashSet;

        let mut labels = HashSet::new();
        let mut descriptions = HashSet::new();
        for field in GameOptionField::ALL {
            assert!(labels.insert(field.label_key()), "{field:?}");
            assert!(descriptions.insert(field.description_key()), "{field:?}");
            let next = field.changed(GameOptions::DEFAULT, Step::Next);
            let prev = field.changed(GameOptions::DEFAULT, Step::Previous);
            assert_ne!(next, GameOptions::DEFAULT, "{field:?}");
            assert_ne!(prev, GameOptions::DEFAULT, "{field:?}");
            assert_eq!(
                field.changed(next, Step::Previous),
                GameOptions::DEFAULT,
                "{field:?}"
            );
        }
    }
}
