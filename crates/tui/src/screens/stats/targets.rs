//! The places of the statistics screen a click reaches by name.

use super::{Button, StatsScreen};
use crate::headless::regions::Regions;
use crate::widgets::footer::FooterMap;

impl StatsScreen {
    pub(crate) fn dev_footer(&self) -> &FooterMap {
        &self.footer
    }

    /// The games are named by their place in the history, the newest first.
    pub(crate) fn dev_regions(&self, regions: &mut Regions) {
        regions.cover(self.track);
        if self.running()
            && let Some(rect) = self.progress_rect
        {
            regions.button("check.stop", rect);
        }
        for (button, rect) in &self.buttons {
            regions.button(button_id(*button), *rect);
        }
        for (index, rect) in &self.rows {
            regions.entry(format!("game.{}", index + 1), *rect);
        }
    }
}

const fn button_id(button: Button) -> &'static str {
    match button {
        Button::Replay => "replay",
        Button::Copy => "copy",
        Button::Check => "check",
        Button::CheckAll => "check_all",
        Button::Back => "back",
    }
}
