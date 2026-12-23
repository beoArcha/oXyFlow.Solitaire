//! The places of the main menu a click reaches by name.

use super::{MainMenu, Stage, entries};
use crate::headless::regions::Regions;
use crate::screens::ViewCtx;
use crate::widgets::footer::FooterMap;

impl MainMenu {
    pub(crate) fn dev_footer(&self) -> Option<&FooterMap> {
        match &self.stage {
            Stage::Items => Some(&self.footer),
            Stage::Games(picker) => Some(picker.dev_footer()),
            Stage::Seed(screen) => screen.clickable_footer(),
        }
    }

    pub(crate) fn dev_regions(&self, ctx: &ViewCtx<'_>, regions: &mut Regions) {
        match &self.stage {
            Stage::Items => self.item_regions(ctx, regions),
            Stage::Games(picker) => picker.dev_regions(regions),
            Stage::Seed(screen) => screen.dev_regions(regions),
        }
    }

    fn item_regions(&self, ctx: &ViewCtx<'_>, regions: &mut Regions) {
        self.picker.dev_regions(regions);
        if self.picker.is_open() {
            return;
        }
        if !ctx.settings.low_vision_offered {
            regions.button("banner.yes", self.banner.yes);
            regions.button("banner.not_now", self.banner.not_now);
        }
        for (item, rect) in entries(ctx.saved.is_some()).iter().zip(self.list.hits()) {
            regions.entry(item.id(), *rect);
        }
    }
}
