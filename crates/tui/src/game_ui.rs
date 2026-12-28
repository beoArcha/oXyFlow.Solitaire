//! How the interface presents the games: their names, rule options, hints and rules pages.
//!
//! Names of variants and families put together from the stable key core gives them, so the
//! interface holds no second list that can drift from [`GameFamily::ALL`] or [`Variant::ALL`].

pub mod option_ui;
pub(crate) mod pages;
pub mod variant_ui;

use oxysol_core::{GameFamily, Variant};

use self::pages::Page;
use self::pages::data::{
    BELLE_LUCIE, CANFIELD, FREECELL, GOLF, KLONDIKE, MONTE_CARLO, PYRAMID, SCORPION, SPIDER,
    TRIPEAKS, YUKON,
};
use crate::layout::{
    BoardLayout, ColumnsLayout, FansLayout, GridLayout, PeaksLayout, PyramidLayout,
};

/// The part of a localization key that every variant name shares.
const VARIANT_PREFIX: &str = "common.variant.";

/// The part of a localization key that every game-menu heading shares.
const FAMILY_TITLE_PREFIX: &str = "menu.family.";

/// The part of a localization key that every rules tab shares.
const RULES_NAME_PREFIX: &str = "rules.game.";

/// Localization key of the name of `variant`.
pub fn variant_label_key(variant: Variant) -> String {
    format!("{VARIANT_PREFIX}{}", variant.rules().key())
}

/// Localization key of the game-menu heading of `family`.
pub fn family_title_key(family: GameFamily) -> String {
    format!("{FAMILY_TITLE_PREFIX}{}", family.key())
}

/// Localization key of the name of `family` on its rules tab.
pub fn rules_name_key(family: GameFamily) -> String {
    format!("{RULES_NAME_PREFIX}{}", family.key())
}

/// What the interface states about one family beyond its names: whether the menu marks it as
/// popular, which board places the piles of its variants, and which rules page explains it.
pub struct FamilyUi {
    pub popular: bool,
    pub board: &'static dyn BoardLayout,
    pub page: &'static Page,
}

const KLONDIKE_UI: FamilyUi = FamilyUi {
    popular: true,
    board: &ColumnsLayout,
    page: &KLONDIKE,
};

const SPIDER_UI: FamilyUi = FamilyUi {
    popular: true,
    board: &ColumnsLayout,
    page: &SPIDER,
};

const FREECELL_UI: FamilyUi = FamilyUi {
    popular: true,
    board: &ColumnsLayout,
    page: &FREECELL,
};

const PYRAMID_UI: FamilyUi = FamilyUi {
    popular: true,
    board: &PyramidLayout,
    page: &PYRAMID,
};

const YUKON_UI: FamilyUi = FamilyUi {
    popular: false,
    board: &ColumnsLayout,
    page: &YUKON,
};

const SCORPION_UI: FamilyUi = FamilyUi {
    popular: false,
    board: &ColumnsLayout,
    page: &SCORPION,
};

const GOLF_UI: FamilyUi = FamilyUi {
    popular: false,
    board: &ColumnsLayout,
    page: &GOLF,
};

const TRIPEAKS_UI: FamilyUi = FamilyUi {
    popular: false,
    board: &PeaksLayout,
    page: &TRIPEAKS,
};

const CANFIELD_UI: FamilyUi = FamilyUi {
    popular: false,
    board: &ColumnsLayout,
    page: &CANFIELD,
};

const BELLE_LUCIE_UI: FamilyUi = FamilyUi {
    popular: false,
    board: &FansLayout,
    page: &BELLE_LUCIE,
};

const MONTE_CARLO_UI: FamilyUi = FamilyUi {
    popular: false,
    board: &GridLayout,
    page: &MONTE_CARLO,
};

/// The interface entry of `family`: one exhaustive table of the families.
pub fn family_ui(family: GameFamily) -> &'static FamilyUi {
    match family {
        GameFamily::Klondike => &KLONDIKE_UI,
        GameFamily::Spider => &SPIDER_UI,
        GameFamily::FreeCell => &FREECELL_UI,
        GameFamily::Pyramid => &PYRAMID_UI,
        GameFamily::Yukon => &YUKON_UI,
        GameFamily::Scorpion => &SCORPION_UI,
        GameFamily::Golf => &GOLF_UI,
        GameFamily::TriPeaks => &TRIPEAKS_UI,
        GameFamily::Canfield => &CANFIELD_UI,
        GameFamily::BelleLucie => &BELLE_LUCIE_UI,
        GameFamily::MonteCarlo => &MONTE_CARLO_UI,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use oxysol_core::achievements::REGISTRY;
    use oxysol_core::{
        Card, CardId, DrawCount, PileRef, PileSnapshot, Rank, Suit, TableCard, Variant,
    };
    use ratatui::layout::Rect;

    use super::*;
    use crate::events::{achievement_condition_key, achievement_name_key};
    use crate::i18n::{Catalog, Locale, parse_catalog, set_locale, t};
    use crate::layout::{BoardLayout, InterfaceSize};

    fn catalog(locale: Locale) -> Catalog {
        let areas = locale.sources().areas.iter().copied();
        parse_catalog(areas).unwrap_or_else(|error| panic!("{locale:?}: {error}"))
    }

    /// The text of `key` in the catalog of `locale` itself: [`crate::i18n::t`] falls back to
    /// `en-US` and would hide a key that a translation lacks.
    fn text_of(catalog: &Catalog, key: &str) -> String {
        let text = catalog
            .get(key)
            .unwrap_or_else(|| panic!("no text for {key}"));
        assert_ne!(text, key, "the text of {key} is the key");
        assert!(!text.is_empty(), "the text of {key} is empty");
        text.clone()
    }

    #[test]
    fn every_variant_and_family_has_a_name_of_its_own_in_every_offered_locale() {
        for locale in Locale::offered() {
            let catalog = catalog(locale);
            let mut variant_names = HashSet::new();
            for variant in Variant::ALL {
                let key = variant_label_key(variant);
                assert!(
                    variant_names.insert(text_of(&catalog, &key)),
                    "{locale:?} names two variants `{key}`"
                );
            }
            let mut titles = HashSet::new();
            let mut rules_names = HashSet::new();
            for family in GameFamily::ALL {
                let title = family_title_key(family);
                assert!(
                    titles.insert(text_of(&catalog, &title)),
                    "{locale:?} names two families `{title}`"
                );
                let rules_name = rules_name_key(family);
                assert!(
                    rules_names.insert(text_of(&catalog, &rules_name)),
                    "{locale:?} names two rules tabs `{rules_name}`"
                );
            }
        }
    }

    #[test]
    fn every_achievement_has_a_name_and_a_condition_in_every_offered_locale() {
        for locale in Locale::offered() {
            let catalog = catalog(locale);
            for entry in REGISTRY {
                let name = achievement_name_key(entry.id())
                    .unwrap_or_else(|| panic!("no name key for {}", entry.id()));
                text_of(&catalog, &name);
                let condition = achievement_condition_key(entry.id())
                    .unwrap_or_else(|| panic!("no condition key for {}", entry.id()));
                text_of(&catalog, &condition);
            }
        }
        assert!(achievement_name_key("no_such_achievement").is_none());
        assert!(achievement_condition_key("no_such_achievement").is_none());
    }

    #[test]
    fn the_table_marks_the_popular_families() {
        let table = [
            (GameFamily::Klondike, true),
            (GameFamily::Spider, true),
            (GameFamily::FreeCell, true),
            (GameFamily::Pyramid, true),
            (GameFamily::Yukon, false),
            (GameFamily::Scorpion, false),
            (GameFamily::Golf, false),
            (GameFamily::TriPeaks, false),
            (GameFamily::Canfield, false),
            (GameFamily::BelleLucie, false),
            (GameFamily::MonteCarlo, false),
        ];
        for (family, popular) in table {
            assert_eq!(family_ui(family).popular, popular, "{family:?}");
        }
    }

    /// A pile with one face-up card, enough for a board to place it.
    fn one_card(pile: PileRef) -> PileSnapshot {
        PileSnapshot {
            pile,
            cards: vec![TableCard {
                card: Card {
                    id: CardId(0),
                    suit: Suit::Spades,
                    rank: Rank::Ace,
                },
                face_up: true,
            }],
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    enum Placing {
        Columns,
        Fans,
        Grid,
        Pyramid,
        Peaks,
    }

    fn placing(board: &dyn BoardLayout) -> Placing {
        let top_0 = PileRef::Pyramid { row: 0, index: 0 };
        let top_1 = PileRef::Pyramid { row: 0, index: 1 };
        let piles = [
            one_card(PileRef::Tableau(0)),
            one_card(PileRef::Tableau(1)),
            one_card(PileRef::Tableau(5)),
            one_card(top_0),
            one_card(top_1),
        ];
        let geometry = board.compute(
            Variant::Klondike(DrawCount::One),
            &piles,
            Rect::new(0, 0, 200, 60).into(),
            None,
            false,
            InterfaceSize::default(),
        );
        let slot = |pile: PileRef| {
            geometry
                .pile(pile)
                .unwrap_or_else(|| panic!("no place for {pile:?}"))
                .slot
        };
        if geometry.redeal.is_some() {
            return if slot(PileRef::Tableau(5)).y > slot(PileRef::Tableau(0)).y {
                Placing::Grid
            } else {
                Placing::Fans
            };
        }
        if slot(PileRef::Tableau(0)) != slot(PileRef::Tableau(1)) {
            Placing::Columns
        } else if slot(top_1).x.saturating_sub(slot(top_0).x) == geometry.card.width {
            Placing::Pyramid
        } else {
            Placing::Peaks
        }
    }

    #[test]
    fn the_table_gives_every_family_its_board() {
        let table = [
            (GameFamily::Klondike, Placing::Columns),
            (GameFamily::Spider, Placing::Columns),
            (GameFamily::FreeCell, Placing::Columns),
            (GameFamily::Pyramid, Placing::Pyramid),
            (GameFamily::Yukon, Placing::Columns),
            (GameFamily::Scorpion, Placing::Columns),
            (GameFamily::Golf, Placing::Columns),
            (GameFamily::TriPeaks, Placing::Peaks),
            (GameFamily::Canfield, Placing::Columns),
            (GameFamily::BelleLucie, Placing::Fans),
            (GameFamily::MonteCarlo, Placing::Grid),
        ];
        for (family, expected) in table {
            assert_eq!(placing(family_ui(family).board), expected, "{family:?}");
        }
    }

    #[test]
    fn every_page_is_written_about_its_own_family() {
        set_locale(Locale::EnUs);
        let table = [
            (GameFamily::Klondike, "Seven columns hold 1 to 7 cards"),
            (GameFamily::Spider, "Ten columns hold 5 or 6 cards each"),
            (GameFamily::FreeCell, "Four free cells hold one card each"),
            (GameFamily::Pyramid, "form a pyramid of seven rows"),
            (GameFamily::Yukon, "The first holds one face-up card"),
            (
                GameFamily::Scorpion,
                "Scorpion and Wasp: seven columns of seven cards",
            ),
            (
                GameFamily::Golf,
                "Clear all 35 cards from the seven columns",
            ),
            (
                GameFamily::TriPeaks,
                "Clear all 28 cards from the three peaks",
            ),
            (GameFamily::Canfield, "Thirteen cards form the reserve"),
            (
                GameFamily::BelleLucie,
                "Seventeen fans hold three face-up cards",
            ),
            (
                GameFamily::MonteCarlo,
                "Twenty-five face-up cards form a 5x5 grid",
            ),
        ];
        for (family, sentence) in table {
            let page = family_ui(family).page;
            let keys = page
                .goal
                .iter()
                .chain(page.layout)
                .chain(page.moves)
                .chain(page.tips)
                .chain([&page.controls_note])
                .chain(page.controls.iter().map(|control| &control.text));
            let texts: Vec<String> = keys.map(|key| t(key).into_owned()).collect();
            assert!(
                texts.iter().any(|text| text.contains(sentence)),
                "{family:?} lacks `{sentence}` in {texts:?}"
            );
        }
    }
}
