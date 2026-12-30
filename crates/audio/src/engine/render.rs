//! Sample rendering, gain ramping, soft clipping, and the fade and pause of the music under a win,
//! an audition or a hold.

use oxysol_music::{Kit, Synth};

use super::Engine;

#[derive(Debug, Clone, Copy)]
pub(super) struct GainRamp {
    current: f32,
    target: f32,
    step: f32,
}

impl GainRamp {
    pub(super) const fn new(initial: f32) -> Self {
        Self {
            current: initial,
            target: initial,
            step: 0.0,
        }
    }

    pub(super) const fn target(self) -> f32 {
        self.target
    }

    pub(super) fn is_settled_zero(self) -> bool {
        self.current <= 0.0 && self.target <= 0.0
    }

    pub(super) fn snap(&mut self, value: f32) {
        self.current = value;
        self.target = value;
        self.step = 0.0;
    }

    pub(super) fn ramp_to(&mut self, target: f32, ramp_samples: f32) {
        self.target = target;
        let diff = (target - self.current).abs();
        if diff <= f32::EPSILON {
            self.current = target;
            self.step = 0.0;
        } else {
            self.step = diff / ramp_samples.max(1.0);
        }
    }

    pub(super) fn next(&mut self) -> f32 {
        if self.current < self.target {
            self.current = (self.current + self.step).min(self.target);
        } else if self.current > self.target {
            self.current = (self.current - self.step).max(self.target);
        }
        self.current
    }
}

pub(super) struct EffectVoice {
    pub synth: Synth,
    pub entry: Option<usize>,
    pub gain: GainRamp,
}

impl EffectVoice {
    pub(super) fn new(sample_rate: u32, kit: Kit) -> Self {
        Self {
            synth: Synth::new(sample_rate, kit),
            entry: None,
            gain: GainRamp::new(0.0),
        }
    }

    pub(super) fn stop(&mut self) {
        self.synth.stop();
        self.entry = None;
    }
}

impl Engine {
    pub(super) fn render_block(&mut self, block: &mut [f32]) {
        block.fill(0.0);
        let count = block.len();
        self.advance_listen();
        self.render_effects(block, count);
        if self.equalizer.is_flat() {
            self.render_win(block, count);
            self.render_audition(block);
            self.render_music(block);
        } else {
            self.render_equalized_sources(block, count);
        }
        for sample in block.iter_mut() {
            *sample = (*sample * self.master_gain.next()).tanh();
        }
        self.count_listen(u32::try_from(count).unwrap_or(u32::MAX));
    }

    fn render_effects(&mut self, block: &mut [f32], count: usize) {
        for voice in &mut self.effects {
            if voice.synth.is_finished() {
                voice.entry = None;
                continue;
            }
            mix_synth(
                &mut voice.synth,
                &mut self.scratch[..count],
                block,
                &mut voice.gain,
            );
        }
    }

    fn render_win(&mut self, dst: &mut [f32], count: usize) {
        if self.win.is_finished() {
            self.win_entry = None;
        } else {
            mix_synth(
                &mut self.win,
                &mut self.scratch[..count],
                dst,
                &mut self.win_gain,
            );
        }
    }

    fn render_equalized_sources(&mut self, block: &mut [f32], count: usize) {
        let mut eq_buf = [0.0_f32; super::INTERNAL_BLOCK];
        let eq_slice = &mut eq_buf[..count];
        self.render_win(eq_slice, count);
        self.prepare_audition();
        if self.audition.is_effect() {
            self.render_audition_audio(block);
        } else {
            self.render_audition_audio(eq_slice);
        }
        self.render_music(eq_slice);
        self.equalizer.process(eq_slice);
        for (dst, src) in block.iter_mut().zip(eq_slice.iter()) {
            *dst += *src;
        }
    }

    fn render_music(&mut self, block: &mut [f32]) {
        let win_holds =
            self.mix.fades_on_win() && !self.win.is_finished() && self.win_gain.target() > 0.0;
        let suppress = win_holds || self.music_suppressed();
        if self.current_music.is_some()
            && self.playlist.len() > 0
            && self.music.is_finished()
            && !suppress
            && !self.listen_active()
        {
            self.start_next_music();
        }
        if self.music.is_finished() {
            self.music_fade = if suppress { 0.0 } else { 1.0 };
            return;
        }
        if self.current_music.is_some() && suppress {
            self.fade_out_music(block);
        } else {
            self.play_or_fade_in_music(block);
        }
    }

    fn fade_out_music(&mut self, block: &mut [f32]) {
        if self.music_fade <= 0.0 {
            return;
        }
        let steps_to_zero = (self.music_fade / self.fade_out_step).ceil() as usize;
        let count = block.len().min(steps_to_zero).max(1);
        let scratch = &mut self.scratch[..count];
        self.music.fill(scratch);
        for (dst, src) in block.iter_mut().zip(scratch.iter()) {
            self.music_fade = (self.music_fade - self.fade_out_step).max(0.0);
            *dst += *src * self.music_gain.next() * self.music_fade;
        }
    }

    fn play_or_fade_in_music(&mut self, block: &mut [f32]) {
        let scratch = &mut self.scratch[..block.len()];
        self.music.fill(scratch);
        if self.music_fade >= 1.0 {
            for (dst, src) in block.iter_mut().zip(scratch.iter()) {
                *dst += *src * self.music_gain.next();
            }
            return;
        }
        let ramp = self.current_music.is_some();
        for (dst, src) in block.iter_mut().zip(scratch.iter()) {
            if ramp {
                self.music_fade = (self.music_fade + self.fade_in_step).min(1.0);
            }
            *dst += *src * self.music_gain.next() * self.music_fade;
        }
    }
}

fn mix_synth(synth: &mut Synth, scratch: &mut [f32], block: &mut [f32], gain: &mut GainRamp) {
    synth.fill(scratch);
    for (dst, src) in block.iter_mut().zip(scratch.iter()) {
        *dst += *src * gain.next();
    }
}
