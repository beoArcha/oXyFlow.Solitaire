//! The buttons of the seed field a click reaches by name.

use super::{Button, SeedField};
use crate::headless::regions::Regions;

impl SeedField {
    pub(in crate::screens::main_menu) fn dev_regions(&self, regions: &mut Regions) {
        for (button, rect) in &self.buttons {
            let id = match button {
                Button::Continue => "continue",
                Button::Back => "back",
            };
            regions.button(id, *rect);
        }
    }
}
