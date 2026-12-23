//! The places of the settings a click reaches by name.

use super::SettingsScreen;
use super::dependencies::is_blocked;
use super::options::{Field, SoundField};
use super::view::is_unavailable_field;
use crate::headless::regions::{Regions, key_name};
use crate::screens::ViewCtx;
use crate::widgets::footer::FooterMap;
use crate::widgets::sound_row::SoundRow;

impl SettingsScreen {
    pub(crate) fn dev_footer(&self) -> &FooterMap {
        &self.footer
    }

    pub(crate) fn dev_regions(&self, ctx: &ViewCtx<'_>, regions: &mut Regions) {
        for (index, rect) in &self.listen {
            regions.button(format!("{}.listen", self.row_id(*index)), *rect);
        }
        for (index, field) in self.active_fields().iter().enumerate() {
            if let Some(row) = self.working_slider(*field, ctx) {
                row.dev_regions(self.row_id(index), true, regions);
            }
        }
        regions.cover(self.track);
        self.tab_regions(regions);
        if let Some(arrows) = &self.arrows {
            let id = self.row_id(arrows.row);
            regions.button(format!("{id}.previous"), arrows.left);
            regions.button(format!("{id}.next"), arrows.right);
        }
        for (index, rect) in &self.rows {
            regions.entry(self.row_id(*index), *rect);
        }
    }

    fn tab_regions(&self, regions: &mut Regions) {
        let Some(bar) = &self.tab_bar else {
            return;
        };
        regions.button("tabs.previous", bar.previous);
        regions.button("tabs.next", bar.next);
        for (tab, rect) in &bar.tabs {
            regions.tab(tab.id(), *rect);
        }
    }

    fn row_id(&self, index: usize) -> &'static str {
        let field = self.active_fields().get(index);
        field.map_or("", |field| key_name(field.label_key()))
    }

    /// The sound row of `field` while its slider can be used; otherwise a click on the row only
    /// tells why not, as on any other row.
    fn working_slider(&self, field: Field, ctx: &ViewCtx<'_>) -> Option<&SoundRow> {
        let Field::Sound(SoundField::Slider(slider)) = field else {
            return None;
        };
        if is_unavailable_field(field, ctx) || is_blocked(field, ctx) {
            return None;
        }
        self.sound_rows.get(slider.slot())
    }
}
