use super::{EFFECT_VOICES, Engine};
use crate::library::{SoundKey, SoundKind, Tag};

impl Engine {
    pub(super) fn play(&mut self, key: SoundKey) {
        let Some(style_idx) = self.mix.style() else {
            return;
        };
        let Some(kind) = self.library.sound_kind(key) else {
            return;
        };
        match kind {
            SoundKind::Music => {}
            SoundKind::Win => {
                self.end_listen();
                self.play_win(key);
            }
            SoundKind::Effect => self.play_effect(key, style_idx),
        }
    }

    fn play_win(&mut self, key: SoundKey) {
        let Some(entry) = self.library.shared_entry(key) else {
            return;
        };
        if !self.mix.is_on(entry) {
            return;
        }
        self.start_win(entry);
    }

    pub(super) fn start_win(&mut self, entry: usize) {
        let Some(seq) = self.library.entry_sequence(entry) else {
            return;
        };
        if self.win.start(seq).is_ok() {
            self.win_entry = Some(entry);
            self.win_gain.snap(self.mix.gain(entry));
        }
    }

    fn play_effect(&mut self, key: SoundKey, style_idx: usize) {
        let Some(entry) = self.library.effect_entry(key, style_idx) else {
            return;
        };
        if !self.mix.is_on(entry) {
            return;
        }
        let Some(seq) = self.library.entry_sequence(entry) else {
            return;
        };
        let slot = self.next_effect_slot();
        let voice = &mut self.effects[slot];
        if voice.synth.start(seq).is_ok() {
            voice.entry = Some(entry);
            voice.gain.snap(self.mix.gain(entry));
        }
    }

    pub(super) fn stop_tag(&mut self, tag: Tag) {
        if self.listen_uses_tag(tag) {
            self.end_listen();
        }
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
            self.audition.set_kit(kit.clone());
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
        self.prune_win();
    }

    /// The win of a running listen follows the level while it plays and nothing else touches it, so
    /// a switch cannot cut it or lift its fade-out.
    fn prune_win(&mut self) {
        let Some(entry) = self.win_entry else {
            return;
        };
        if self.listen_active() {
            if self.listen_in_win() {
                self.win_gain
                    .ramp_to(self.mix.gain(entry), self.gain_ramp_samples);
            }
        } else if self.mix.is_on(entry) {
            self.win_gain
                .ramp_to(self.mix.gain(entry), self.gain_ramp_samples);
        } else {
            self.win.stop();
            self.win_entry = None;
        }
    }

    pub(super) fn silence_all(&mut self) {
        self.end_listen();
        self.playlist.clear();
        self.stop_music();
        self.win.stop();
        self.win_entry = None;
        self.audition.end();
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
