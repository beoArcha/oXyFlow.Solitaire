//! The places of the achievements screen a click reaches by name.

use oxysol_core::achievements::REGISTRY;

use super::AchievementsScreen;
use crate::headless::regions::Regions;
use crate::widgets::footer::FooterMap;

impl AchievementsScreen {
    pub(crate) fn dev_footer(&self) -> &FooterMap {
        &self.footer
    }

    pub(crate) fn dev_regions(&self, regions: &mut Regions) {
        regions.cover(self.track);
        if let Some(rect) = self.back_rect {
            regions.button("back", rect);
        }
        for (index, rect) in &self.rows {
            if let Some(entry) = REGISTRY.get(*index) {
                regions.entry(entry.id(), *rect);
            }
        }
    }
}
