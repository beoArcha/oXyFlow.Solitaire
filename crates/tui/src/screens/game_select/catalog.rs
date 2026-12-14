//! The structure of the game menu: the heading of a family, its variants and the games that carry
//! the popularity star. The order of the menu is the order of [`GameFamily::ALL`], and of
//! [`Variant::ALL`] inside a family.

use oxysol_core::{GameFamily, Variant};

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
}
