//! Whether a command can be heard under a mix, and so is worth waking a paused output for.

use super::{Library, Mix, SoundKey, SoundKind, Tag};

impl Library {
    pub(crate) fn is_mix_audible(&self, mix: &Mix) -> bool {
        mix.style().is_some()
            && mix.master() > 0.0
            && (0..self.entries.len()).any(|idx| mix.is_on(idx) && mix.gain(idx) > 0.0)
    }

    pub(crate) fn is_scene_audible(&self, tag: Option<Tag>, mix: &Mix) -> bool {
        let Some(tag) = tag else {
            return false;
        };
        mix.style().is_some()
            && mix.master() > 0.0
            && self
                .music_entries
                .iter()
                .copied()
                .any(|idx| self.entry_has_tag(idx, tag) && mix.is_on(idx) && mix.gain(idx) > 0.0)
    }

    pub(crate) fn is_sound_audible(&self, key: SoundKey, mix: &Mix) -> bool {
        let Some(style_idx) = mix.style() else {
            return false;
        };
        if mix.master() <= 0.0 {
            return false;
        }
        let entry = match self.sound_kind(key) {
            Some(SoundKind::Effect) => self.effect_entry(key, style_idx),
            Some(SoundKind::Music | SoundKind::Win) => self.shared_entry(key),
            None => None,
        };
        entry.is_some_and(|idx| mix.is_on(idx) && mix.gain(idx) > 0.0)
    }
}
