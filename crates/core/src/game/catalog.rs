//! The families a program offers, as a value handed to the code that walks over all games.

use super::{GameFamily, Variant};

/// The families in whose order the menu, the statistics and a scan walk over the games.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Catalog {
    families: &'static [GameFamily],
}

impl Catalog {
    /// Every family, in menu order.
    pub const STANDARD: Self = Self {
        families: &GameFamily::ALL,
    };

    /// A catalog of `families`, in the order given.
    pub const fn new(families: &'static [GameFamily]) -> Self {
        Self { families }
    }

    /// The families of the catalog, in catalog order.
    pub fn families(self) -> impl Iterator<Item = GameFamily> {
        self.families.iter().copied()
    }

    /// The variants of `family` in the order of [`Variant::ALL`]; empty when the catalog
    /// does not hold `family`.
    pub fn variants_of(self, family: GameFamily) -> impl Iterator<Item = Variant> {
        Variant::ALL
            .into_iter()
            .filter(move |variant| variant.family() == family && self.families.contains(&family))
    }

    /// Every variant of every family of the catalog, family by family in catalog order.
    pub fn variants(self) -> impl Iterator<Item = Variant> {
        self.families().flat_map(move |family| {
            Variant::ALL
                .into_iter()
                .filter(move |variant| variant.family() == family)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standard_catalog_walks_the_variants_in_the_order_of_the_list() {
        let walked: Vec<Variant> = Catalog::STANDARD.variants().collect();
        assert_eq!(walked, Variant::ALL.to_vec());
    }
}
