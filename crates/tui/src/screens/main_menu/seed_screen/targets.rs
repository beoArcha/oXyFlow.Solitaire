//! The places of the seed screen a click reaches by name.

use super::{CHOICES, Page, SeedScreen};
use crate::click_targets::{Regions, key_name};

impl SeedScreen {
    /// The curated seeds are named by their seed, the played games by their place in the list,
    /// because the same seed can be played more than once.
    pub(crate) fn dev_regions(&self, regions: &mut Regions) {
        let ids: Vec<String> = match &self.page {
            Page::Typing(field) => return field.dev_regions(regions),
            Page::Options => CHOICES
                .iter()
                .map(|choice| key_name(choice.label_key()).to_owned())
                .collect(),
            Page::Played => (1..=self.played.len())
                .map(|place| format!("game.{place}"))
                .collect(),
            Page::Levels { entries, .. } => entries
                .iter()
                .map(|entry| format!("seed.{}", entry.seed))
                .collect(),
        };
        for (id, rect) in ids.into_iter().zip(self.list.hits()) {
            regions.entry(id, *rect);
        }
    }
}
