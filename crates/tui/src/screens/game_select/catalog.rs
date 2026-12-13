//! The structure of the game menu: the heading of a family, its variants and the games that carry
//! the popularity star. The order of the menu is the order of [`GameFamily::ALL`], and of
//! [`Variant::ALL`] inside a family.

use oxysol_core::{GameFamily, Variant};

/// Localization key of the heading of `family`.
pub(super) const fn title_key(family: GameFamily) -> &'static str {
    match family {
        GameFamily::Klondike => "menu.family.klondike",
        GameFamily::Spider => "menu.family.spider",
        GameFamily::FreeCell => "menu.family.free_cell",
        GameFamily::Pyramid => "menu.family.pyramid",
        GameFamily::Yukon => "menu.family.yukon",
        GameFamily::Scorpion => "menu.family.scorpion",
        GameFamily::Golf => "menu.family.golf",
        GameFamily::TriPeaks => "menu.family.tri_peaks",
    }
}

/// Whether the game menu marks `variant` with the popularity star.
pub(super) fn is_popular(variant: Variant) -> bool {
    match variant.family() {
        GameFamily::Klondike | GameFamily::Spider | GameFamily::FreeCell | GameFamily::Pyramid => {
            true
        }
        GameFamily::Yukon | GameFamily::Scorpion | GameFamily::Golf | GameFamily::TriPeaks => false,
    }
}

/// The variants of `family` in the order of [`Variant::ALL`].
pub(super) fn variants_of(family: GameFamily) -> impl Iterator<Item = Variant> {
    Variant::ALL
        .into_iter()
        .filter(move |variant| variant.family() == family)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variant_is_offered_under_its_family_once() {
        let mut offered = Vec::new();
        for family in GameFamily::ALL {
            let variants: Vec<Variant> = variants_of(family).collect();
            offered.extend(variants);
        }
        assert_eq!(
            offered,
            Variant::ALL.to_vec(),
            "the menu offers every variant once, in the order of the list"
        );
    }

    #[test]
    fn the_menu_heading_and_the_rules_tab_end_in_the_key_of_the_family() {
        for family in GameFamily::ALL {
            let heading = title_key(family);
            let tab = crate::widgets::overlay::name_key(family);
            assert!(
                heading.ends_with(family.key()),
                "{family:?}: `{heading}` does not end in `{}`",
                family.key()
            );
            assert!(
                tab.ends_with(family.key()),
                "{family:?}: `{tab}` does not end in `{}`",
                family.key()
            );
        }
    }

    #[test]
    fn only_the_four_popular_families_carry_the_star() {
        for variant in Variant::ALL {
            let popular = matches!(
                variant.family(),
                GameFamily::Klondike
                    | GameFamily::Spider
                    | GameFamily::FreeCell
                    | GameFamily::Pyramid
            );
            assert_eq!(is_popular(variant), popular, "{variant:?}");
        }
    }
}
