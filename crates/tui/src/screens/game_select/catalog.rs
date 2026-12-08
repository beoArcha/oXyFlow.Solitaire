//! The structure of the game menu: the families the games belong to, in the order of
//! [`GameFamily::ALL`], and which games carry the popularity star.

use crate::settings::GameGroup;
use oxysol_core::{GameFamily, Variant};

/// A menu group wrapping a core [`GameFamily`]. The order of [`Family::ALL`] follows
/// [`GameFamily::ALL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Family(GameFamily);

const fn all_families() -> [Family; GameFamily::ALL.len()] {
    let mut out = [Family(GameFamily::ALL[0]); GameFamily::ALL.len()];
    let mut index = 0;
    while index < GameFamily::ALL.len() {
        out[index] = Family(GameFamily::ALL[index]);
        index += 1;
    }
    out
}

impl Family {
    pub(super) const ALL: [Family; GameFamily::ALL.len()] = all_families();

    pub(super) const fn of(variant: Variant) -> Family {
        Family(variant.family())
    }

    pub(super) const fn title_key(self) -> &'static str {
        match self.0 {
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

    pub(super) const fn group(self) -> GameGroup {
        GameGroup::from_family(self.0)
    }
}

/// Whether the game menu marks `variant` with the popularity star.
pub(super) const fn is_popular(variant: Variant) -> bool {
    match variant.family() {
        GameFamily::Klondike | GameFamily::Spider | GameFamily::FreeCell | GameFamily::Pyramid => {
            true
        }
        GameFamily::Yukon | GameFamily::Scorpion | GameFamily::Golf | GameFamily::TriPeaks => false,
    }
}

/// The variants of `family` in the order of [`Variant::ALL`].
pub(super) fn variants_of(family: Family) -> impl Iterator<Item = Variant> {
    Variant::ALL
        .into_iter()
        .filter(move |variant| Family::of(*variant) == family)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_families_mirror_game_family_order_and_titles() {
        let families: Vec<GameFamily> = Family::ALL.into_iter().map(|family| family.0).collect();
        assert_eq!(families, GameFamily::ALL);
        for variant in Variant::ALL {
            assert_eq!(Family::of(variant), Family(variant.family()), "{variant:?}");
            let expected_popular = matches!(
                variant.family(),
                GameFamily::Klondike
                    | GameFamily::Spider
                    | GameFamily::FreeCell
                    | GameFamily::Pyramid
            );
            assert_eq!(is_popular(variant), expected_popular, "{variant:?}");
        }
    }
}
