//! A small polyphonic synthesizer that plays a [`Sequence`]; mono, `f32` samples in `[-1, 1]`.

mod seek;
mod voice;
mod voice_setup;

use std::sync::Arc;

use thiserror::Error;

use super::sequence::{Event, EventKind, Sequence};
use super::timbre::Kit;
use voice::{FadeTail, NoteStart, Voice};

/// The number of simultaneous voices a synthesizer has unless told otherwise.
pub const DEFAULT_VOICE_LIMIT: usize = 32;
/// Minimum capacity of the pre-allocated 2 ms fade-out tail pool, in tail slots.
pub const MIN_FADE_TAIL_LIMIT: usize = 64;
/// Fade-tail pool capacity as a multiple of `voice_limit`, floored by [`MIN_FADE_TAIL_LIMIT`].
const FADE_TAIL_VOICE_MULTIPLIER: usize = 2;
/// Duration in seconds over which cut or stolen voices ramp linearly to silence (2 ms).
const FADE_SECONDS: f32 = 0.002;
/// Linear gain applied to the mixed voice sum before the `tanh` soft limiter.
const MASTER_GAIN: f32 = 0.5;
/// Lowest playback speed supported by [`Synth::set_speed_percent`], in percent of normal speed.
pub const MIN_SPEED_PERCENT: u8 = 50;
/// Highest playback speed supported by [`Synth::set_speed_percent`], in percent of normal speed.
pub const MAX_SPEED_PERCENT: u8 = 150;
/// Normal playback speed in percent.
pub const DEFAULT_SPEED_PERCENT: u8 = 100;
/// Step between adjacent speed settings in percent.
pub const SPEED_STEP_PERCENT: u8 = 5;
/// Denominator for fixed-point speed percentages (`speed_percent / SPEED_SCALE`).
const SPEED_SCALE: u64 = 100;

/// Clamps a playback speed percentage to [`MIN_SPEED_PERCENT`]..=[`MAX_SPEED_PERCENT`].
pub const fn clamp_speed_percent(percent: u8) -> u8 {
    if percent < MIN_SPEED_PERCENT {
        MIN_SPEED_PERCENT
    } else if percent > MAX_SPEED_PERCENT {
        MAX_SPEED_PERCENT
    } else {
        percent
    }
}

/// Failure to start a sequence.
#[derive(Debug, Error)]
pub enum SynthError {
    #[error("the sequence was loaded for {sequence} Hz but the synthesizer runs at {synth} Hz")]
    SampleRateMismatch { synth: u32, sequence: u32 },
}

struct Playback {
    sequence: Arc<Sequence>,
    cursor: usize,
    position: u64,
    position_frac: u8,
}

struct FadePool {
    slots: Vec<FadeTail>,
}

impl FadePool {
    fn new(voice_limit: usize) -> Self {
        let capacity = voice_limit
            .saturating_mul(FADE_TAIL_VOICE_MULTIPLIER)
            .max(MIN_FADE_TAIL_LIMIT);
        Self {
            slots: vec![FadeTail::idle(); capacity],
        }
    }

    fn push(&mut self, voice: Voice, fade_samples: f32, scale: f32) {
        if !voice.is_active() || voice.amplitude() <= 0.0 || scale <= 0.0 {
            return;
        }
        let tail = FadeTail::start(voice, fade_samples, scale);
        if let Some(slot) = self.slots.iter_mut().find(|slot| !slot.is_active()) {
            *slot = tail;
            return;
        }
        if let Some(slot) = self
            .slots
            .iter_mut()
            .min_by(|a, b| a.amplitude().total_cmp(&b.amplitude()))
        {
            *slot = tail;
        }
    }

    fn has_active(&self) -> bool {
        self.slots.iter().any(FadeTail::is_active)
    }

    fn next_sample(&mut self) -> f32 {
        self.slots
            .iter_mut()
            .filter(|slot| slot.is_active())
            .map(FadeTail::next_sample)
            .sum()
    }
}

/// Plays one sequence at a time through a fixed pool of voices. `fill` never allocates.
///
/// Interrupted voices (stolen on overflow, replaced by [`Synth::start`], or cut by
/// [`Synth::stop`]) move into a pre-allocated pool of `max(64, 2 * voice_limit)` fading tails
/// that ramp to silence over 2 ms. If more than that many voices are cut within 2 ms, the
/// quietest existing tail is dropped.
pub struct Synth {
    sample_rate: u32,
    kit: Kit,
    voices: Vec<Voice>,
    seek_times: Vec<u64>,
    voices_fade: f32,
    tails: FadePool,
    playback: Option<Playback>,
    speed_percent: u8,
    started_notes: u64,
}

impl Synth {
    pub fn new(sample_rate: u32, kit: Kit) -> Self {
        Self::with_voice_limit(sample_rate, DEFAULT_VOICE_LIMIT, kit)
    }

    /// A synthesizer with `voice_limit` voices (at least one). When all are busy, the quietest
    /// released voice is stolen first, or the oldest voice if none is released.
    pub fn with_voice_limit(sample_rate: u32, voice_limit: usize, kit: Kit) -> Self {
        let limit = voice_limit.max(1);
        Self {
            sample_rate,
            kit,
            voices: vec![Voice::idle(); limit],
            seek_times: vec![0; limit],
            voices_fade: 1.0,
            tails: FadePool::new(limit),
            playback: None,
            speed_percent: DEFAULT_SPEED_PERCENT,
            started_notes: 0,
        }
    }

    /// Replaces the active timbre kit while keeping the playback position and active voices.
    pub fn set_kit(&mut self, kit: Kit) {
        self.kit = kit;
    }

    /// Sets playback speed in percent (`50..=150`), keeping pitch, active voices and position.
    pub fn set_speed_percent(&mut self, percent: u8) {
        self.speed_percent = clamp_speed_percent(percent);
    }

    /// Current playback speed in percent (`50..=150`).
    pub fn speed_percent(&self) -> u8 {
        self.speed_percent
    }

    /// Replaces whatever is playing. Active voices of the previous sequence fade out over 2 ms.
    pub fn start(&mut self, sequence: Arc<Sequence>) -> Result<(), SynthError> {
        self.start_at(sequence, 0)
    }

    /// Replaces whatever is playing with `sequence` starting at `position` samples; events before
    /// that position are skipped and the next one fires on its own sample. Active voices of the
    /// previous sequence fade out over 2 ms. A position at or past the end leaves nothing playing.
    pub fn start_at(&mut self, sequence: Arc<Sequence>, position: u64) -> Result<(), SynthError> {
        if sequence.sample_rate() != self.sample_rate {
            return Err(SynthError::SampleRateMismatch {
                synth: self.sample_rate,
                sequence: sequence.sample_rate(),
            });
        }
        self.cut_active_voices();
        self.voices_fade = 1.0;
        let position = position.min(sequence.length());
        self.playback = (position < sequence.length()).then(|| {
            let cursor = sequence
                .events()
                .partition_point(|event| event.sample < position);
            Playback {
                sequence,
                cursor,
                position,
                position_frac: 0,
            }
        });
        Ok(())
    }

    /// The current sample position in the playing sequence, or `None` when nothing plays.
    pub fn position(&self) -> Option<u64> {
        self.playback.as_ref().map(|playback| playback.position)
    }

    /// The length in samples of the playing sequence, or `None` when nothing plays.
    pub fn sequence_length(&self) -> Option<u64> {
        self.playback
            .as_ref()
            .map(|playback| playback.sequence.length())
    }

    /// Stops the sequence; active voices fade out over 2 ms.
    pub fn stop(&mut self) {
        self.playback = None;
        self.cut_active_voices();
        self.voices_fade = 1.0;
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|voice| voice.is_active()).count()
    }

    /// True when no sequence is playing and every voice and fading tail has gone quiet.
    pub fn is_finished(&self) -> bool {
        self.playback.is_none() && self.active_voices() == 0 && !self.tails.has_active()
    }

    /// Overwrites `out` with the next samples.
    pub fn fill(&mut self, out: &mut [f32]) {
        for slot in out.iter_mut() {
            *slot = self.next_sample();
        }
    }

    fn next_sample(&mut self) -> f32 {
        while let Some(event) = self.take_due_event() {
            self.apply(event);
        }
        let mut mixed: f32 = self.voices.iter_mut().map(Voice::next_sample).sum();
        if self.voices_fade < 1.0 {
            mixed *= self.voices_fade;
            self.voices_fade = (self.voices_fade + 1.0 / self.fade_samples().max(1.0)).min(1.0);
        }
        if self.tails.has_active() {
            mixed += self.tails.next_sample();
        }
        self.advance_position();
        (mixed * MASTER_GAIN).tanh()
    }

    fn take_due_event(&mut self) -> Option<Event> {
        let playback = self.playback.as_mut()?;
        let event = *playback.sequence.events().get(playback.cursor)?;
        if event.sample > playback.position {
            return None;
        }
        playback.cursor += 1;
        Some(event)
    }

    fn advance_position(&mut self) {
        let Some(playback) = self.playback.as_mut() else {
            return;
        };
        if self.speed_percent == DEFAULT_SPEED_PERCENT && playback.position_frac == 0 {
            playback.position += 1;
        } else {
            let sum = u64::from(playback.position_frac) + u64::from(self.speed_percent);
            playback.position += sum / SPEED_SCALE;
            playback.position_frac = (sum % SPEED_SCALE) as u8;
        }
        if playback.position < playback.sequence.length() {
            return;
        }
        self.playback = None;
        self.release_all();
    }

    fn apply(&mut self, event: Event) {
        match event.kind {
            EventKind::NoteOn {
                channel,
                key,
                velocity,
                program,
            } => self.note_on(
                NoteStart {
                    channel,
                    key,
                    velocity,
                },
                program,
            ),
            EventKind::NoteOff { channel, key } => self.note_off(channel, key),
        }
    }

    fn fade_samples(&self) -> f32 {
        FADE_SECONDS * self.sample_rate as f32
    }

    fn cut_active_voices(&mut self) {
        let fade_samples = self.fade_samples();
        let scale = self.voices_fade;
        for voice in &mut self.voices {
            if voice.is_active() {
                self.tails.push(*voice, fade_samples, scale);
                voice.silence();
            }
        }
    }

    fn note_on(&mut self, note: NoteStart, program: u8) {
        let Some(timbre) = self.kit.timbre_for(note.channel, note.key, program) else {
            return;
        };
        self.started_notes += 1;
        let order = self.started_notes;
        let sample_rate = self.sample_rate as f32;
        let Some(index) = self.select_voice() else {
            return;
        };
        let fade_samples = self.fade_samples();
        let scale = self.voices_fade;
        let Some(voice) = self.voices.get_mut(index) else {
            return;
        };
        let displaced = *voice;
        voice.start(note, &timbre, sample_rate, order);
        self.tails.push(displaced, fade_samples, scale);
    }

    fn select_voice(&self) -> Option<usize> {
        if let Some(index) = self.voices.iter().position(|voice| !voice.is_active()) {
            return Some(index);
        }
        if let Some((index, _)) = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, voice)| voice.is_released())
            .min_by(|(_, a), (_, b)| {
                a.amplitude()
                    .total_cmp(&b.amplitude())
                    .then_with(|| a.order().cmp(&b.order()))
            })
        {
            return Some(index);
        }
        self.voices
            .iter()
            .enumerate()
            .min_by_key(|(_, voice)| voice.order())
            .map(|(index, _)| index)
    }

    fn note_off(&mut self, channel: u8, key: u8) {
        let held = self
            .voices
            .iter_mut()
            .filter(|voice| voice.is_held(channel, key))
            .min_by_key(|voice| voice.order());
        if let Some(voice) = held {
            voice.release();
        }
    }

    fn release_all(&mut self) {
        self.voices.iter_mut().for_each(Voice::release);
    }
}

/// Renders a whole sequence, including the release tails, into a buffer. For tests and tools.
pub fn render(sequence: Arc<Sequence>, kit: Kit) -> Vec<f32> {
    let mut synth = Synth::new(sequence.sample_rate(), kit);
    let mut out = Vec::new();
    if synth.start(sequence).is_err() {
        return out;
    }
    while !synth.is_finished() {
        out.push(synth.next_sample());
    }
    out
}

#[cfg(test)]
mod quality_tests;
#[cfg(test)]
mod seek_tests;
#[cfg(test)]
mod speed_tests;
#[cfg(test)]
mod tests;
