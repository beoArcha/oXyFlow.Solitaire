//! The places around the piles of the board a click reaches by name.

use super::BoardScreen;
use crate::click_targets::{Regions, key_name};
use crate::screens::ViewCtx;
use crate::widgets::footer::FooterMap;

impl BoardScreen {
    pub(crate) fn dev_footer(&self) -> &FooterMap {
        &self.buttons.do_row
    }

    pub(crate) fn dev_controls(&self, ctx: &ViewCtx<'_>, regions: &mut Regions) {
        if self.session.is_none() {
            return;
        }
        let mut button = |id: &str, rect| {
            if let Some(rect) = rect {
                regions.button(id, rect);
            }
        };
        button("stop.position", self.work_hits.here);
        button("stop.status", self.status_stop_rect());
        button("stop.deal", self.work_hits.deal);
        button("panel.guide", self.guide_title_rect());
        button("new_game", self.new_game_rect());
        button("panel.moves", self.moves_title_rect());
        for (rect, input) in self.moves_map.hits() {
            let action = crate::action::Action::from(*input);
            regions.entry(format!("moves.{}", key_name(action.label_key())), *rect);
        }
        if let Some(rect) = self.seed_rect(ctx.now, ctx.glyphs) {
            regions.button("seed", rect);
        }
        if let Some(rect) = self.redeal_rect() {
            let id = if self.is_refill_grid() {
                "close_gaps"
            } else {
                "redeal"
            };
            regions.button(id, rect);
        }
    }
}
