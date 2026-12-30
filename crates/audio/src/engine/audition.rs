//! The audition: sounds the listener tries out. It has its own synthesizer, so nothing else can cut
//! it, it ignores the switches but follows the levels, and the music waits while it plays.

use oxysol_music::{DEFAULT_SPEED_PERCENT, Kit, Synth};

use super::render::GainRamp;
use super::{Engine, INTERNAL_BLOCK, MUSIC_GAIN};
use crate::clip::Clip;
use crate::library::SoundKey;

/// The most sounds one audition plays one after another.
pub const MAX_CLIPS: usize = 2;
/// Denominator for fixed-point speed percentages (`speed_percent / SPEED_SCALE`).
const SPEED_SCALE: u16 = 100;
/// Duration in seconds over which the end of a clip longer than its limit fades out, inside the
/// limit (250 ms).
const CUT_FADE_SECONDS: f32 = 0.25;
/// A stopped synthesizer sounds for 2 ms more. A cut clip stops this long before its limit, so that
/// the next clip, whose gain is not faded, starts without the voices of the cut one.
const CUT_TAIL_SECONDS: f32 = 0.003;

/// Clips played in order. The caller numbers its auditions from 1, so that
/// [`Engine::finished_audition`] can name the one that ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Audition {
    pub id: u32,
    pub clips: [Option<Clip>; MAX_CLIPS],
}

/// Request to move the active audition `id` to `position` samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeekAudition {
    pub id: u32,
    pub position: u64,
}

pub(super) struct AuditionVoice {
    synth: Synth,
    gain: GainRamp,
    entry: Option<usize>,
    is_effect: bool,
    clip_limit: u32,
    frames_left: u32,
    frames_frac: u8,
    cut_fade_frames: f32,
    cut_tail_frames: u32,
    waiting: [Option<Clip>; MAX_CLIPS],
    id: u32,
    finished: u32,
}

impl AuditionVoice {
    pub(super) fn new(sample_rate: u32, kit: Kit) -> Self {
        Self {
            synth: Synth::new(sample_rate, kit),
            gain: GainRamp::new(0.0),
            entry: None,
            is_effect: false,
            clip_limit: 0,
            frames_left: 0,
            frames_frac: 0,
            cut_fade_frames: (CUT_FADE_SECONDS * sample_rate as f32).max(1.0),
            cut_tail_frames: (CUT_TAIL_SECONDS * sample_rate as f32) as u32 + INTERNAL_BLOCK as u32,
            waiting: [None; MAX_CLIPS],
            id: 0,
            finished: 0,
        }
    }

    pub(super) fn is_active(&self) -> bool {
        self.entry.is_some()
    }

    pub(super) fn is_effect(&self) -> bool {
        self.is_effect
    }

    pub(super) fn set_kit(&mut self, kit: Kit) {
        self.synth.set_kit(kit);
    }

    pub(super) fn set_speed_percent(&mut self, percent: u8) {
        self.synth.set_speed_percent(percent);
    }

    pub(super) fn end(&mut self) {
        self.synth.stop();
        self.entry = None;
        self.waiting = [None; MAX_CLIPS];
        self.finished = self.id;
    }

    fn clip_is_over(&self) -> bool {
        self.frames_left == 0 || self.synth.is_finished()
    }

    fn stop_before_limit(&mut self) {
        if self.is_active() && self.frames_left <= self.cut_tail_frames {
            self.synth.stop();
        }
    }

    fn mix_into(&mut self, block: &mut [f32], scratch: &mut [f32]) {
        self.synth.fill(scratch);
        for (dst, src) in block.iter_mut().zip(scratch.iter()) {
            let cut = if self.entry.is_some() {
                (self.frames_left as f32 / self.cut_fade_frames).min(1.0)
            } else {
                1.0
            };
            *dst += *src * self.gain.next() * cut;
            if self.entry.is_some() {
                let speed = self.synth.speed_percent();
                if speed == DEFAULT_SPEED_PERCENT && self.frames_frac == 0 {
                    self.frames_left = self.frames_left.saturating_sub(1);
                } else {
                    let sum = u16::from(self.frames_frac) + u16::from(speed);
                    self.frames_left = self
                        .frames_left
                        .saturating_sub(u32::from(sum / SPEED_SCALE));
                    self.frames_frac = (sum % SPEED_SCALE) as u8;
                }
            }
        }
    }
}

impl Engine {
    /// The id of the last audition that ended, by itself or by [`super::Command::EndAudition`]; 0
    /// before the first.
    pub fn finished_audition(&self) -> u32 {
        self.audition.finished.max(self.listen.finished())
    }

    pub(super) fn start_audition(&mut self, audition: Audition) {
        self.end_listen();
        self.audition.end();
        self.audition.id = audition.id;
        self.audition.waiting = audition.clips;
        self.start_next_clip();
    }

    pub(super) fn seek_audition(&mut self, seek: SeekAudition) {
        if !self.audition.is_active() || self.audition.id != seek.id {
            return;
        }
        let Some(length) = self.audition.synth.sequence_length() else {
            self.audition.end();
            return;
        };
        if seek.position >= length {
            self.audition.end();
            return;
        }
        self.audition.synth.seek_to(seek.position);
        let consumed = u32::try_from(seek.position).unwrap_or(u32::MAX);
        self.audition.frames_left = self.audition.clip_limit.saturating_sub(consumed);
        self.audition.frames_frac = 0;
        if self.audition.frames_left == 0 {
            self.audition.end();
        }
    }

    pub(super) fn set_audition_speed(&mut self, percent: u8) {
        self.audition.set_speed_percent(percent);
    }

    #[cfg(test)]
    pub(crate) fn audition_speed(&self) -> u8 {
        self.audition.synth.speed_percent()
    }

    #[cfg(test)]
    pub(crate) fn audition_position(&self) -> Option<u64> {
        self.audition
            .is_active()
            .then(|| self.audition.synth.position())
            .flatten()
    }

    pub(super) fn follow_audition_level(&mut self) {
        if let Some(entry) = self.audition.entry {
            let gain = self.clip_gain(entry);
            self.audition.gain.ramp_to(gain, self.gain_ramp_samples);
        }
    }

    pub(super) fn render_audition(&mut self, block: &mut [f32]) {
        self.prepare_audition();
        self.render_audition_audio(block);
    }

    pub(super) fn prepare_audition(&mut self) {
        if self.audition.is_active() && self.audition.clip_is_over() {
            self.start_next_clip();
        }
        self.audition.stop_before_limit();
    }

    pub(super) fn render_audition_audio(&mut self, block: &mut [f32]) {
        if !self.audition.synth.is_finished() {
            let scratch = &mut self.scratch[..block.len()];
            self.audition.mix_into(block, scratch);
        }
    }

    fn start_next_clip(&mut self) {
        while let Some(clip) = self.audition.waiting.iter_mut().find_map(Option::take) {
            if self.start_clip(clip) {
                return;
            }
        }
        self.audition.end();
    }

    fn start_clip(&mut self, clip: Clip) -> bool {
        let Some(entry) = self.resolve_entry(clip.sound) else {
            return false;
        };
        let Some(sequence) = self.library.entry_sequence(entry) else {
            return false;
        };
        if clip.frames == 0 || self.audition.synth.start(sequence).is_err() {
            return false;
        }
        let gain = self.clip_gain(entry);
        self.audition.gain.snap(gain);
        self.audition.entry = Some(entry);
        self.audition.is_effect = self.library.entry_is_effect(entry);
        self.audition.clip_limit = clip.frames;
        self.audition.frames_left = clip.frames;
        self.audition.frames_frac = 0;
        true
    }

    fn resolve_entry(&self, sound: SoundKey) -> Option<usize> {
        let style = self.mix.style()?;
        self.library.entry_for(sound, style)
    }

    fn clip_gain(&self, entry: usize) -> f32 {
        let trim = if self.library.music_entries().contains(&entry) {
            MUSIC_GAIN
        } else {
            1.0
        };
        trim * self.mix.gain(entry)
    }
}
