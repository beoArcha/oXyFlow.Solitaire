//! The places of the language selector a click reaches by name.

use super::LanguagePicker;
use crate::headless::regions::Regions;
use crate::i18n::Locale;

impl LanguagePicker {
    /// The open list takes every click, so only its languages have names then.
    pub(crate) fn dev_regions(&self, regions: &mut Regions) {
        let spots = &self.spots;
        if self.is_open() {
            let offered = Locale::offered();
            let shown = offered.iter().skip(spots.list_offset);
            for (locale, rect) in shown.zip(&spots.entries) {
                regions.entry(format!("language.{}", locale.id()), *rect);
            }
            return;
        }
        regions.button("language.previous", spots.left);
        regions.button("language.next", spots.right);
        regions.button("language.open", spots.down);
        regions.button("language", spots.body);
    }
}
