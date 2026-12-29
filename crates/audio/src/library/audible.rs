//! Whether a command can be heard under a mix, and so is worth waking a paused output for.

use super::{Library, Mix, SoundKey, Tag};

fn is_entry_audible(mix: &Mix, entry: usize) -> bool {
    mix.is_on(entry) && mix.gain(entry) > 0.0
}

impl Library {
    pub(crate) fn is_mix_audible(&self, mix: &Mix) -> bool {
        mix.style().is_some()
            && mix.master() > 0.0
            && (0..self.entries.len()).any(|idx| is_entry_audible(mix, idx))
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
                .any(|idx| self.entry_has_tag(idx, tag) && is_entry_audible(mix, idx))
    }

    pub(crate) fn is_sound_audible(&self, key: SoundKey, mix: &Mix) -> bool {
        let Some(style_idx) = mix.style() else {
            return false;
        };
        if mix.master() <= 0.0 {
            return false;
        }
        self.entry_for(key, style_idx)
            .is_some_and(|idx| is_entry_audible(mix, idx))
    }
}
