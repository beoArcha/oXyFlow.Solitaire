//! What the developer tools read from the drawn settings: the places a click reaches by name, and
//! the interface size that fell back.

use super::SettingsScreen;
use super::dependencies::is_blocked;
use super::options::{Field, SoundField};
use super::view::is_unavailable_field;
use crate::click_targets::{Regions, key_name};
use crate::i18n::{t, tf};
use crate::screens::ViewCtx;
use crate::widgets::footer::FooterMap;
use crate::widgets::sound_row::SoundRow;

impl SettingsScreen {
    /// Records that the board uses a smaller interface size than the chosen one, with the note the
    /// row must show. The note is built here and not taken from the row, or a row that lost it
    /// would never be found.
    pub(super) fn record_interface_fallback(&self, ctx: &ViewCtx<'_>) {
        let chosen = ctx.settings.interface_size;
        let Some((at, used)) = self.board_scale else {
            return;
        };
        let fields = self.active_fields();
        let row = self
            .rows
            .iter()
            .find(|(index, _)| fields.get(*index) == Some(&Field::InterfaceSize));
        if let Some((_, place)) = row.filter(|_| at == chosen && used < chosen) {
            let (value, used) = (t(chosen.label_key()), t(used.label_key()));
            let note = tf(
                "settings.value.using_step",
                &[("value", &value), ("used", &used)],
            );
            crate::trace::record_fallback("interface size", note, *place);
        }
    }

    pub(crate) fn dev_footer(&self) -> &FooterMap {
        &self.footer
    }

    pub(crate) fn dev_regions(&self, ctx: &ViewCtx<'_>, regions: &mut Regions) {
        for (index, rect) in &self.marks {
            regions.button(format!("{}.reset", self.row_id(*index)), *rect);
        }
        for (index, rect) in &self.listen {
            regions.button(format!("{}.listen", self.row_id(*index)), *rect);
        }
        for (index, field) in self.active_fields().iter().copied().enumerate() {
            if let Some(row) = self.working_slider(field, ctx) {
                row.dev_regions(self.row_id(index), true, regions);
            }
        }
        self.season_regions(regions);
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

    /// The two controls of the season rows.
    fn season_regions(&self, regions: &mut Regions) {
        for (index, rect) in &self.choices {
            regions.button(format!("{}.choice", self.row_id(*index)), *rect);
            let switch = self.values.iter().find(|(row, _)| row == index);
            if let Some((_, switch)) = switch {
                regions.button(format!("{}.switch", self.row_id(*index)), *switch);
            }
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
