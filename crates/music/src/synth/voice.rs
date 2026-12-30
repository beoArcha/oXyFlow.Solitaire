//! One oscillator with an ADSR envelope.

use std::f32::consts::TAU;

use super::voice_setup::{
    SEMITONES_PER_OCTAVE, frequency, low_pass_alpha, noise_seed, steps, sweep_setup,
};
use crate::timbre::{Timbre, Waveform};

/// Maximum MIDI note-on velocity (`0..=127`), used to normalize velocity to `0..=1` linear gain.
const MAX_VELOCITY: f32 = 127.0;
/// Maximum phase increment in cycles per sample (half the sample rate, Nyquist). A faster phase
/// step would alias and leave the `0..1` phase range.
const NYQUIST_INCREMENT: f32 = 0.5;
/// Duty cycle of the square oscillator as a fraction of one period (`0..1`).
const SQUARE_DUTY_CYCLE: f32 = 0.5;
/// Numerical Recipes 32-bit LCG multiplier for deterministic oscillator noise.
const NOISE_LCG_MULTIPLIER: u32 = 1_664_525;
/// Numerical Recipes 32-bit LCG increment for deterministic oscillator noise.
const NOISE_LCG_INCREMENT: u32 = 1_013_904_223;
/// Right shift extracting the top 23 bits of the 32-bit noise state (`0..2^23`).
const NOISE_SHIFT_BITS: u32 = 9;
/// Scale factor mapping the shifted 23-bit noise integer (`0..2^23`) into `[0, 2)` before
/// subtracting `1.0` for `[-1, 1)` linear amplitude.
const NOISE_STEP: f32 = 1.0 / 4_194_304.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct NoteStart {
    pub channel: u8,
    pub key: u8,
    pub velocity: u8,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Voice {
    stage: Stage,
    channel: u8,
    key: u8,
    order: u64,
    waveform: Waveform,
    phase: f32,
    increment: f32,
    target_increment: f32,
    sweep_remaining: u32,
    sweep_semitones: f32,
    sweep_step: f32,
    noise_state: u32,
    filter_on: bool,
    filter_alpha: f32,
    filtered: f32,
    level: f32,
    gain: f32,
    sustain: f32,
    attack_step: f32,
    decay_step: f32,
    release_samples: f32,
    release_step: f32,
}

impl Voice {
    pub const fn idle() -> Self {
        Self {
            stage: Stage::Idle,
            channel: 0,
            key: 0,
            order: 0,
            waveform: Waveform::Sine,
            phase: 0.0,
            increment: 0.0,
            target_increment: 0.0,
            sweep_remaining: 0,
            sweep_semitones: 0.0,
            sweep_step: 0.0,
            noise_state: 0,
            filter_on: false,
            filter_alpha: 0.0,
            filtered: 0.0,
            level: 0.0,
            gain: 0.0,
            sustain: 0.0,
            attack_step: 0.0,
            decay_step: 0.0,
            release_samples: 1.0,
            release_step: 0.0,
        }
    }

    pub fn start(&mut self, note: NoteStart, timbre: &Timbre, sample_rate: f32, order: u64) {
        let attack = steps(timbre.attack, sample_rate);
        let decay = steps(timbre.decay, sample_rate);
        let target_increment = frequency(note.key) / sample_rate;
        let (increment, sweep_remaining, sweep_semitones, sweep_step) = sweep_setup(
            target_increment,
            timbre.sweep,
            timbre.sweep_time,
            sample_rate,
        );
        *self = Self {
            stage: Stage::Attack,
            channel: note.channel,
            key: note.key,
            order,
            waveform: timbre.waveform,
            phase: 0.0,
            increment,
            target_increment,
            sweep_remaining,
            sweep_semitones,
            sweep_step,
            noise_state: noise_seed(order),
            filter_on: timbre.cutoff.is_some(),
            filter_alpha: timbre
                .cutoff
                .map_or(0.0, |cutoff| low_pass_alpha(cutoff, sample_rate)),
            filtered: 0.0,
            level: 0.0,
            gain: timbre.gain * f32::from(note.velocity) / MAX_VELOCITY,
            sustain: timbre.sustain,
            attack_step: 1.0 / attack,
            decay_step: (1.0 - timbre.sustain) / decay,
            release_samples: steps(timbre.release, sample_rate),
            release_step: 0.0,
        };
    }

    pub fn release(&mut self) {
        if self.is_active() && self.stage != Stage::Release {
            self.release_step = self.level / self.release_samples;
            self.stage = Stage::Release;
        }
    }

    pub fn silence(&mut self) {
        *self = Self::idle();
    }

    pub fn is_active(&self) -> bool {
        self.stage != Stage::Idle
    }

    pub fn is_released(&self) -> bool {
        self.stage == Stage::Release
    }

    pub(super) fn is_silent_sustain(&self) -> bool {
        self.stage == Stage::Sustain && self.level <= 0.0
    }

    pub fn advance_fast(&mut self, samples: u64) {
        if samples == 0 || !self.is_active() {
            return;
        }
        self.advance_envelope_fast(samples);
        if !self.is_active() {
            return;
        }
        let unswept = self.advance_sweep_fast(samples);
        if unswept > 0 {
            let next = (f64::from(self.phase) + f64::from(self.target_increment) * unswept as f64)
                .rem_euclid(1.0);
            self.phase = next as f32;
        }
    }

    fn advance_envelope_fast(&mut self, mut remaining: u64) {
        while remaining > 0 {
            match self.stage {
                Stage::Idle | Stage::Sustain => return,
                Stage::Attack => remaining = self.skip_attack(remaining),
                Stage::Decay => remaining = self.skip_decay(remaining),
                Stage::Release => {
                    self.skip_release(remaining);
                    return;
                }
            }
        }
    }

    fn skip_attack(&mut self, remaining: u64) -> u64 {
        let needed = steps_needed(1.0 - f64::from(self.level), f64::from(self.attack_step));
        if remaining >= needed {
            self.level = 1.0;
            self.stage = Stage::Decay;
            remaining - needed
        } else {
            self.level = (f64::from(self.level) + remaining as f64 * f64::from(self.attack_step))
                .min(1.0) as f32;
            0
        }
    }

    fn skip_decay(&mut self, remaining: u64) -> u64 {
        if self.decay_step <= 0.0 {
            self.level = self.sustain;
            self.stage = Stage::Sustain;
            return 0;
        }
        let needed = steps_needed(
            f64::from(self.level) - f64::from(self.sustain),
            f64::from(self.decay_step),
        );
        if remaining >= needed {
            self.level = self.sustain;
            self.stage = Stage::Sustain;
            remaining - needed
        } else {
            self.level = (f64::from(self.level) - remaining as f64 * f64::from(self.decay_step))
                .max(f64::from(self.sustain)) as f32;
            0
        }
    }

    fn skip_release(&mut self, remaining: u64) {
        if self.release_step <= 0.0 {
            self.silence();
            return;
        }
        let needed = steps_needed(f64::from(self.level), f64::from(self.release_step));
        if remaining >= needed {
            self.silence();
        } else {
            self.level = (f64::from(self.level) - remaining as f64 * f64::from(self.release_step))
                .max(0.0) as f32;
        }
    }

    fn advance_sweep_fast(&mut self, samples: u64) -> u64 {
        if self.sweep_remaining == 0 {
            return samples;
        }
        let swept_steps = samples.min(u64::from(self.sweep_remaining));
        self.sweep_remaining -= swept_steps as u32;
        if self.sweep_remaining == 0 {
            self.increment = self.target_increment;
            self.sweep_semitones = 0.0;
        } else {
            self.sweep_semitones -= self.sweep_step * swept_steps as f32;
            self.increment = swept(self.target_increment, self.sweep_semitones);
        }
        samples - swept_steps
    }

    pub fn amplitude(&self) -> f32 {
        self.level * self.gain
    }

    pub fn is_held(&self, channel: u8, key: u8) -> bool {
        self.is_active()
            && self.stage != Stage::Release
            && self.channel == channel
            && self.key == key
    }

    pub fn order(&self) -> u64 {
        self.order
    }

    pub fn next_sample(&mut self) -> f32 {
        if !self.advance_envelope() {
            return 0.0;
        }
        let raw = oscillator(
            self.waveform,
            self.phase,
            self.increment,
            &mut self.noise_state,
        );
        let tone = self.low_pass(raw);
        let value = tone * self.level * self.gain;
        self.phase += self.increment;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        self.advance_sweep();
        value
    }

    fn advance_sweep(&mut self) {
        if self.sweep_remaining == 0 {
            return;
        }
        self.sweep_remaining -= 1;
        if self.sweep_remaining == 0 {
            self.increment = self.target_increment;
            self.sweep_semitones = 0.0;
        } else {
            self.sweep_semitones -= self.sweep_step;
            self.increment = swept(self.target_increment, self.sweep_semitones);
        }
    }

    /// The one-pole low-pass of the program. Without a `cutoff` the input passes through unchanged,
    /// bit for bit.
    fn low_pass(&mut self, input: f32) -> f32 {
        if !self.filter_on {
            return input;
        }
        self.filtered += self.filter_alpha * (input - self.filtered);
        self.filtered
    }

    fn advance_envelope(&mut self) -> bool {
        match self.stage {
            Stage::Idle => return false,
            Stage::Attack => {
                self.level += self.attack_step;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                self.level -= self.decay_step;
                if self.level <= self.sustain {
                    self.level = self.sustain;
                    self.stage = Stage::Sustain;
                }
            }
            Stage::Sustain => {}
            Stage::Release => {
                self.level -= self.release_step;
                if self.level <= 0.0 {
                    self.silence();
                    return false;
                }
            }
        }
        true
    }
}

/// A cut or stolen voice fading linearly to silence over 2 ms.
#[derive(Debug, Clone, Copy)]
pub(super) struct FadeTail {
    voice: Voice,
    fade: f32,
    fade_step: f32,
}

impl FadeTail {
    pub const fn idle() -> Self {
        Self {
            voice: Voice::idle(),
            fade: 0.0,
            fade_step: 0.0,
        }
    }

    pub fn start(voice: Voice, fade_samples: f32, scale: f32) -> Self {
        Self {
            voice,
            fade: scale.clamp(0.0, 1.0),
            fade_step: 1.0 / fade_samples.max(1.0),
        }
    }

    pub fn is_active(&self) -> bool {
        self.fade > 0.0 && self.voice.is_active()
    }

    pub fn amplitude(&self) -> f32 {
        self.voice.amplitude() * self.fade
    }

    pub fn next_sample(&mut self) -> f32 {
        if !self.is_active() {
            return 0.0;
        }
        let sample = self.voice.next_sample() * self.fade;
        self.fade -= self.fade_step;
        if self.fade <= 0.0 || !self.voice.is_active() {
            self.fade = 0.0;
            self.voice.silence();
        }
        sample
    }
}

pub(super) fn swept(target_increment: f32, semitones: f32) -> f32 {
    (target_increment * (semitones / SEMITONES_PER_OCTAVE).exp2()).min(NYQUIST_INCREMENT)
}

fn steps_needed(distance: f64, step: f64) -> u64 {
    if distance <= 0.0 || step <= 0.0 {
        return 0;
    }
    (distance / step).ceil().min(u64::MAX as f64) as u64
}

/// One step of a 32-bit linear congruential generator (the Numerical Recipes constants), mapped
/// into `[-1, 1)` linear amplitude. Deterministic and allocation-free.
fn noise_sample(state: &mut u32) -> f32 {
    *state = state
        .wrapping_mul(NOISE_LCG_MULTIPLIER)
        .wrapping_add(NOISE_LCG_INCREMENT);
    (*state >> NOISE_SHIFT_BITS) as f32 * NOISE_STEP - 1.0
}

fn poly_blep(phase: f32, increment: f32) -> f32 {
    if increment <= 0.0 || increment >= NYQUIST_INCREMENT {
        return 0.0;
    }
    if phase < increment {
        let t = phase / increment;
        t + t - t * t - 1.0
    } else if phase > 1.0 - increment {
        let t = (phase - 1.0) / increment;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

fn oscillator(waveform: Waveform, phase: f32, increment: f32, noise: &mut u32) -> f32 {
    match waveform {
        Waveform::Sine => (phase * TAU).sin(),
        Waveform::Square => {
            if phase < SQUARE_DUTY_CYCLE {
                1.0
            } else {
                -1.0
            }
        }
        Waveform::Saw => (2.0 * phase - 1.0) - poly_blep(phase, increment),
        Waveform::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
        Waveform::Noise => noise_sample(noise),
    }
}
