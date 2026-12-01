//! Mixes the cues and the music of a [`Bank`] into one mono signal, through one synthesizer per cue voice
//! and one for the music loop. Pure: no device and no clock. `fill` never allocates.

use oxysol_tui::audio::{AudioChannel, AudioOptions, SoundCue};

use super::bank::Bank;
use super::synth::{Synth, SynthError};

/// Cues that can sound at the same time; a new cue takes over the oldest voice when all are busy.
pub const CUE_VOICES: usize = 8;
/// Frames rendered per step of [`Mixer::fill`]; the scratch buffer holds one step.
pub const BLOCK_FRAMES: usize = 512;
const MUSIC_GAIN: f32 = 0.5;
const PERCENT: f32 = 100.0;

struct CueVoice {
    synth: Synth,
    channel: AudioChannel,
}

impl CueVoice {
    fn new(sample_rate: u32, bank: &Bank) -> Self {
        Self {
            synth: Synth::new(sample_rate, bank.programs().clone()),
            channel: AudioChannel::Game,
        }
    }
}

pub struct Mixer {
    bank: Bank,
    cues: Vec<CueVoice>,
    music: Synth,
    settings: AudioOptions,
    next_steal: usize,
    scratch: Vec<f32>,
}

impl Mixer {
    /// A silent mixer for `bank` at `sample_rate`. Call [`Mixer::configure`] before the first `fill`.
    pub fn new(sample_rate: u32, bank: Bank) -> Self {
        let cues = (0..CUE_VOICES)
            .map(|_| CueVoice::new(sample_rate, &bank))
            .collect();
        let music = Synth::new(sample_rate, bank.programs().clone());
        let mut settings = AudioOptions::default();
        settings.master = 0;
        Self {
            bank,
            cues,
            music,
            settings,
            next_steal: 0,
            scratch: vec![0.0; BLOCK_FRAMES],
        }
    }

    /// Applies clamped channel levels and switches. Turning a channel off stops only that channel;
    /// turning music on starts its loop.
    pub fn configure(&mut self, settings: &AudioOptions) -> Result<(), SynthError> {
        let music_was_on = self.settings.music.enabled;
        self.settings = settings.clamped();
        for channel in AudioChannel::ALL {
            if !self.settings.channel(channel).enabled {
                self.stop(channel);
            }
        }
        if self.settings.music.enabled && !music_was_on {
            self.start_music()?;
        }
        Ok(())
    }

    /// Starts `cue` on a free voice, or on the oldest one when all are busy. Does nothing while its
    /// channel is off or the style has no sound for the cue.
    pub fn play(&mut self, cue: SoundCue) -> Result<(), SynthError> {
        let channel = cue.channel();
        if !self.settings.channel(channel).enabled {
            return Ok(());
        }
        let Some(sequence) = self.bank.cue(cue) else {
            return Ok(());
        };
        let index = self.cue_voice();
        match self.cues.get_mut(index) {
            Some(voice) => {
                voice.channel = channel;
                voice.synth.start(sequence, false)
            }
            None => Ok(()),
        }
    }

    /// Stops one channel immediately without changing its switch or level.
    pub fn stop(&mut self, channel: AudioChannel) {
        if channel == AudioChannel::Music {
            self.music.stop();
            return;
        }
        self.cues
            .iter_mut()
            .filter(|voice| voice.channel == channel)
            .for_each(|voice| voice.synth.stop());
    }

    /// Overwrites `out` with the mixed signal in `[-1, 1]`.
    pub fn fill(&mut self, out: &mut [f32]) {
        for block in out.chunks_mut(BLOCK_FRAMES) {
            self.render(block);
        }
    }

    fn start_music(&mut self) -> Result<(), SynthError> {
        match self.bank.music() {
            Some(sequence) => self.music.start(sequence, true),
            None => Ok(()),
        }
    }

    fn render(&mut self, block: &mut [f32]) {
        block.fill(0.0);
        for voice in &mut self.cues {
            let gain = level_gain(self.settings.channel(voice.channel).level);
            mix_into(&mut voice.synth, &mut self.scratch, block, gain);
        }
        let music_gain = MUSIC_GAIN * level_gain(self.settings.music.level);
        mix_into(&mut self.music, &mut self.scratch, block, music_gain);
        let master = level_gain(self.settings.master);
        for sample in block.iter_mut() {
            *sample = (*sample * master).tanh();
        }
    }

    fn cue_voice(&mut self) -> usize {
        if let Some(index) = self.cues.iter().position(|voice| voice.synth.is_finished()) {
            return index;
        }
        let index = self.next_steal;
        self.next_steal = (index + 1) % CUE_VOICES;
        index
    }
}

fn level_gain(level: u8) -> f32 {
    f32::from(level.min(100)) / PERCENT
}

fn mix_into(synth: &mut Synth, scratch: &mut [f32], block: &mut [f32], gain: f32) {
    if synth.is_finished() {
        return;
    }
    let count = block.len().min(scratch.len());
    let Some(source) = scratch.get_mut(..count) else {
        return;
    };
    synth.fill(source);
    for (out, sample) in block.iter_mut().zip(source.iter()) {
        *out += sample * gain;
    }
}

#[cfg(test)]
mod tests;
