//! Sample rendering, soft clipping and win music fade/pause logic for [`super::Engine`].

use oxysol_music::{Kit, Synth};

use super::{Engine, MUSIC_GAIN};
use crate::library::SoundKey;

pub(super) struct EffectVoice {
    pub synth: Synth,
    pub key: Option<SoundKey>,
    pub entry: Option<usize>,
}

impl EffectVoice {
    pub(super) fn new(sample_rate: u32, kit: Kit) -> Self {
        Self {
            synth: Synth::new(sample_rate, kit),
            key: None,
            entry: None,
        }
    }

    pub(super) fn stop(&mut self) {
        self.synth.stop();
        self.key = None;
        self.entry = None;
    }
}

impl Engine {
    pub(super) fn render_block(&mut self, block: &mut [f32]) {
        block.fill(0.0);
        if self.mix.style().is_none() {
            return;
        }
        let count = block.len();
        for voice in &mut self.effects {
            if voice.synth.is_finished() {
                continue;
            }
            let gain = voice.entry.map_or(0.0, |entry| self.mix.gain(entry));
            mix_synth(&mut voice.synth, &mut self.scratch[..count], block, gain);
        }
        if !self.win.is_finished() {
            let gain = self.win_entry.map_or(0.0, |entry| self.mix.gain(entry));
            mix_synth(&mut self.win, &mut self.scratch[..count], block, gain);
        }
        self.render_music(block);
        let master = self.mix.master();
        for sample in block.iter_mut() {
            *sample = (*sample * master).tanh();
        }
    }

    fn render_music(&mut self, block: &mut [f32]) {
        let suppress = self.mix.fades_on_win() && !self.win.is_finished();
        if self.music_active && self.playlist.len() > 0 && self.music.is_finished() && !suppress {
            self.start_next_music();
        }
        if self.music.is_finished() {
            self.music_fade = if suppress { 0.0 } else { 1.0 };
            return;
        }
        let gain = self
            .current_music
            .map_or(0.0, |entry| MUSIC_GAIN * self.mix.gain(entry));
        if suppress {
            self.fade_out_music(block, gain);
        } else {
            self.play_or_fade_in_music(block, gain);
        }
    }

    fn fade_out_music(&mut self, block: &mut [f32], gain: f32) {
        if self.music_fade <= 0.0 {
            return;
        }
        let steps_to_zero = (self.music_fade / self.fade_out_step).ceil() as usize;
        let count = block.len().min(steps_to_zero).max(1);
        let scratch = &mut self.scratch[..count];
        self.music.fill(scratch);
        self.music_samples += count as u64;
        for (dst, src) in block.iter_mut().zip(scratch.iter()) {
            self.music_fade = (self.music_fade - self.fade_out_step).max(0.0);
            *dst += *src * gain * self.music_fade;
        }
    }

    fn play_or_fade_in_music(&mut self, block: &mut [f32], gain: f32) {
        let scratch = &mut self.scratch[..block.len()];
        self.music.fill(scratch);
        self.music_samples += block.len() as u64;
        if self.music_fade >= 1.0 {
            for (dst, src) in block.iter_mut().zip(scratch.iter()) {
                *dst += *src * gain;
            }
            return;
        }
        for (dst, src) in block.iter_mut().zip(scratch.iter()) {
            self.music_fade = (self.music_fade + self.fade_in_step).min(1.0);
            *dst += *src * gain * self.music_fade;
        }
    }
}

fn mix_synth(synth: &mut Synth, scratch: &mut [f32], block: &mut [f32], gain: f32) {
    synth.fill(scratch);
    for (dst, src) in block.iter_mut().zip(scratch.iter()) {
        *dst += *src * gain;
    }
}
