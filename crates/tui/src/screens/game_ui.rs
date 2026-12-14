//! Names of variants and families put together from the stable key core gives them, so the
//! interface holds no second list that can drift from [`GameFamily::ALL`] or [`Variant::ALL`].

use oxysol_core::{GameFamily, Variant};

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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use oxysol_core::achievements::REGISTRY;

    use super::*;
    use crate::events::{achievement_condition_key, achievement_name_key};
    use crate::i18n::{Catalog, Locale, parse_catalog};

    fn catalog(locale: Locale) -> Catalog {
        let areas = locale.sources().areas.iter().copied();
        parse_catalog(areas).unwrap_or_else(|error| panic!("{locale:?}: {error}"))
    }

    /// The text of `key` in the catalog of `locale` itself: [`crate::i18n::t`] falls back to `en-US`
    /// and would hide a key that a translation lacks.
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
}
