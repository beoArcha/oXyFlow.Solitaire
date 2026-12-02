use super::{EFFECT_VOICES, Engine};
use crate::library::Tag;

impl Engine {
    pub(super) fn stop_tag(&mut self, tag: Tag) {
        for voice in &mut self.effects {
            if voice
                .entry
                .is_some_and(|entry| self.library.entry_has_tag(entry, tag))
            {
                voice.stop();
            }
        }
        if self
            .win_entry
            .is_some_and(|entry| self.library.entry_has_tag(entry, tag))
        {
            self.win.stop();
            self.win_entry = None;
        }
        if self
            .current_music
            .is_some_and(|entry| self.library.entry_has_tag(entry, tag))
        {
            self.stop_music();
        }
    }

    pub(super) fn apply_style(&mut self, style_idx: usize) {
        if let Some(kit) = self.library.kit_by_index(style_idx) {
            self.music.set_kit(kit.clone());
            self.win.set_kit(kit.clone());
            for voice in &mut self.effects {
                voice.synth.set_kit(kit.clone());
            }
        }
    }

    pub(super) fn prune_disabled_voices(&mut self) {
        for voice in &mut self.effects {
            let Some(entry) = voice.entry else {
                continue;
            };
            if self.mix.is_on(entry) {
                voice
                    .gain
                    .ramp_to(self.mix.gain(entry), self.gain_ramp_samples);
            } else {
                voice.stop();
            }
        }
        if let Some(entry) = self.win_entry {
            if self.mix.is_on(entry) {
                self.win_gain
                    .ramp_to(self.mix.gain(entry), self.gain_ramp_samples);
            } else {
                self.win.stop();
                self.win_entry = None;
            }
        }
    }

    pub(super) fn silence_all(&mut self) {
        self.playlist.clear();
        self.stop_music();
        self.win.stop();
        self.win_entry = None;
        for voice in &mut self.effects {
            voice.stop();
        }
    }

    pub(super) fn next_effect_slot(&mut self) -> usize {
        if let Some(idx) = self.effects.iter().position(|v| v.synth.is_finished()) {
            return idx;
        }
        let idx = self.next_steal;
        self.next_steal = (idx + 1) % EFFECT_VOICES;
        idx
    }
}
