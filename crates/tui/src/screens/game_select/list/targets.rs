//! The rows of the game menu a click reaches by name.

use super::{HitTarget, ListView};
use crate::headless::regions::{Regions, key_name};

impl ListView {
    /// Headings are named only while they fold: they do nothing in a filtered list.
    pub(in crate::screens::game_select) fn dev_regions(&self, folds: bool, regions: &mut Regions) {
        regions.cover(self.track);
        for hit in &self.hits {
            match hit.target {
                HitTarget::Heading(heading) if folds => {
                    let id = format!("group.{}", key_name(&heading.title_key()));
                    regions.entry(id, hit.row);
                }
                HitTarget::Heading(_) => {}
                HitTarget::Item(variant) => {
                    let name = variant.spec().name;
                    regions.button(format!("favourite.{name}"), hit.mark.intersection(hit.row));
                    regions.entry(name, hit.row);
                }
            }
        }
    }
}
