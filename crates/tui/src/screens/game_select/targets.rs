//! The places of the game menu a click reaches by name.

use super::GameSelect;
use super::toggles::SwitchHits;
use crate::headless::regions::Regions;
use crate::widgets::footer::FooterMap;

impl GameSelect {
    pub(crate) fn dev_footer(&self) -> &FooterMap {
        &self.footer
    }

    pub(crate) fn dev_regions(&self, regions: &mut Regions) {
        switch_regions("undo", self.toggle, regions);
        if self.offers_winnable() {
            switch_regions("winnable", self.winnable, regions);
        }
        regions.button("search", self.search_area);
        self.list.dev_regions(!self.filtering(), regions);
    }
}

fn switch_regions(id: &str, hits: SwitchHits, regions: &mut Regions) {
    regions.button(format!("{id}.on"), hits.on);
    regions.button(format!("{id}.off"), hits.off);
    regions.button(id, hits.label);
}
