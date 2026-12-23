use super::super::screen::Active;
use crate::headless::regions::Regions;
use crate::screens::ViewCtx;
use crate::widgets::footer::FooterMap;

impl Active<'_> {
    pub(super) fn dev_footer(&self) -> Option<&FooterMap> {
        match self {
            Active::MainMenu(menu) => menu.dev_footer(),
            Active::GameSelect(select) => Some(select.dev_footer()),
            Active::Board(board) => Some(board.dev_footer()),
            Active::Settings(settings) => Some(settings.dev_footer()),
            Active::Stats(stats) => Some(stats.dev_footer()),
            Active::Achievements(achievements) => Some(achievements.dev_footer()),
        }
    }

    pub(super) fn dev_regions(&self, ctx: &ViewCtx<'_>, regions: &mut Regions) {
        match self {
            Active::MainMenu(menu) => menu.dev_regions(ctx, regions),
            Active::GameSelect(select) => select.dev_regions(regions),
            Active::Board(board) => board.dev_controls(ctx, regions),
            Active::Settings(settings) => settings.dev_regions(ctx, regions),
            Active::Stats(stats) => stats.dev_regions(regions),
            Active::Achievements(achievements) => achievements.dev_regions(regions),
        }
    }
}
