//! Mixes the cues of a [`Bank`] and a random playlist over a [`MusicCatalog`] into one mono
//! signal, through one synthesizer per cue voice and one for music. Pure: no device and no clock.
//! `fill` never allocates.

use std::sync::Arc;

use oxysol_tui::audio::{AudioChannel, AudioOptions, MusicPlace, SoundCue};

use super::bank::{Bank, MusicCatalog, WinSounds};
use super::synth::{Synth, SynthError};

/// Cues that can sound at the same time; a new cue takes over the oldest voice when all are busy.
pub const CUE_VOICES: usize = 8;
/// Frames rendered per step of [`Mixer::fill`]; the scratch buffer holds one step.
pub const BLOCK_FRAMES: usize = 512;
const MUSIC_GAIN: f32 = 0.5;
const PERCENT: f32 = 100.0;

#[derive(Debug, Clone, Copy)]
struct PlaylistRng {
    state: u64,
}

impl PlaylistRng {
    const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn index(&mut self, len: usize) -> usize {
        if len <= 1 {
            return 0;
        }
        let span = u64::try_from(len).unwrap_or(u64::MAX);
        usize::try_from(self.next_u64() % span).unwrap_or(0)
    }
}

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
    catalog: MusicCatalog,
    win_sounds: WinSounds,
    playlist: Vec<usize>,
    current_piece: Option<usize>,
    cues: Vec<CueVoice>,
    music: Synth,
    settings: AudioOptions,
    in_game: bool,
    music_active: bool,
    rng: PlaylistRng,
    next_steal: usize,
    scratch: Vec<f32>,
}

impl Mixer {
    /// A silent mixer for `bank` at `sample_rate` with no music catalog.
    pub fn new(sample_rate: u32, bank: Bank) -> Self {
        Self::with_catalog(sample_rate, bank, MusicCatalog::default(), 0)
    }

    /// A silent mixer for `bank` and `catalog` at `sample_rate`, seeded with `music_seed` for the
    /// playlist RNG. Call [`Mixer::configure`] before the first `fill`.
    pub fn with_catalog(
        sample_rate: u32,
        bank: Bank,
        catalog: MusicCatalog,
        music_seed: u64,
    ) -> Self {
        Self::with_assets(sample_rate, bank, catalog, WinSounds::default(), music_seed)
    }

    /// A silent mixer for `bank`, `catalog` and `win_sounds` at `sample_rate`, seeded with
    /// `music_seed` for the playlist RNG. Call [`Mixer::configure`] before the first `fill`.
    pub fn with_assets(
        sample_rate: u32,
        bank: Bank,
        catalog: MusicCatalog,
        win_sounds: WinSounds,
        music_seed: u64,
    ) -> Self {
        let cues = (0..CUE_VOICES)
            .map(|_| CueVoice::new(sample_rate, &bank))
            .collect();
        let music = Synth::new(sample_rate, bank.programs().clone());
        let playlist = Vec::with_capacity(catalog.pieces().len());
        let settings = AudioOptions {
            master: 0,
            ..AudioOptions::default()
        };
        Self {
            bank,
            catalog,
            win_sounds,
            playlist,
            current_piece: None,
            cues,
            music,
            settings,
            in_game: false,
            music_active: false,
            rng: PlaylistRng::new(music_seed),
            next_steal: 0,
            scratch: vec![0.0; BLOCK_FRAMES],
        }
    }

    /// Applies clamped channel levels, switches, genres and music place immediately. Turning a
    /// channel off stops only that channel; changing genres or place starts, stops or replaces the
    /// current music piece at once.
    pub fn configure(&mut self, settings: &AudioOptions) -> Result<(), SynthError> {
        let was_allowed = self.music_allowed();
        self.settings = settings.clamped();
        for channel in [AudioChannel::Game, AudioChannel::Win, AudioChannel::Menu] {
            if !self.settings.channel(channel).enabled {
                self.stop(channel);
            }
        }
        self.rebuild_playlist();
        let now_allowed = self.music_allowed();
        if !now_allowed {
            self.music.stop();
            self.music_active = false;
            return Ok(());
        }
        if !was_allowed {
            self.music_active = true;
            return self.start_next_music();
        }
        let current_still_allowed = self
            .current_piece
            .is_some_and(|current| self.playlist.contains(&current));
        if self.music_active && !current_still_allowed {
            return self.start_next_music();
        }
        Ok(())
    }

    /// Updates whether the player is currently in a game, applying `MusicPlace::InGameOnly` at once.
    pub fn set_in_game(&mut self, in_game: bool) -> Result<(), SynthError> {
        let was_allowed = self.music_allowed();
        self.in_game = in_game;
        let now_allowed = self.music_allowed();
        if now_allowed == was_allowed {
            return Ok(());
        }
        if now_allowed {
            self.music_active = true;
            self.start_next_music()
        } else {
            self.music.stop();
            self.music_active = false;
            Ok(())
        }
    }

    /// Starts `cue` on a free voice, or on the oldest one when all are busy. Does nothing while its
    /// channel is off or the style has no sound for the cue.
    pub fn play(&mut self, cue: SoundCue) -> Result<(), SynthError> {
        let channel = cue.channel();
        if !self.settings.channel(channel).enabled {
            return Ok(());
        }
        let sequence = match cue {
            SoundCue::Celebration(id) => self
                .win_sounds
                .get(id)
                .or_else(|| self.bank.cue(SoundCue::Win)),
            other => self.bank.cue(other),
        };
        let Some(sequence) = sequence else {
            return Ok(());
        };
        let index = self.cue_voice();
        match self.cues.get_mut(index) {
            Some(voice) => {
                voice.channel = channel;
                voice.synth.start(sequence)
            }
            None => Ok(()),
        }
    }

    /// Stops one channel immediately without changing its switch or level.
    pub fn stop(&mut self, channel: AudioChannel) {
        if channel == AudioChannel::Music {
            self.music.stop();
            self.music_active = false;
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

    /// The catalog id of the piece currently selected for playback, if any.
    pub fn current_piece_id(&self) -> Option<&str> {
        self.current_piece
            .and_then(|index| self.catalog.pieces().get(index))
            .map(|piece| piece.id.as_str())
    }

    /// The catalog index of the piece currently selected for playback, if any.
    pub fn current_piece_index(&self) -> Option<usize> {
        self.current_piece
    }

    /// The current playlist RNG state, so a style swap preserves playlist progression.
    pub fn rng_state(&self) -> u64 {
        self.rng.state
    }

    /// Restores the playlist RNG state and last selected piece from a replaced mixer.
    pub fn resume_playlist(&mut self, music_seed: u64, last_piece: Option<usize>) {
        self.rng = PlaylistRng::new(music_seed);
        self.current_piece = last_piece.filter(|index| *index < self.catalog.pieces().len());
    }

    fn music_allowed(&self) -> bool {
        self.settings.music.enabled
            && !self.playlist.is_empty()
            && (self.in_game || self.settings.music_place == MusicPlace::Everywhere)
    }

    fn rebuild_playlist(&mut self) {
        self.playlist.clear();
        for (index, piece) in self.catalog.pieces().iter().enumerate() {
            if self.settings.genres.contains(piece.genre) {
                self.playlist.push(index);
            }
        }
    }

    fn pick_next_piece(&mut self) -> Option<usize> {
        let len = self.playlist.len();
        if len == 0 {
            return None;
        }
        if len == 1 {
            return self.playlist.first().copied();
        }
        let current_pos = self
            .current_piece
            .and_then(|current| self.playlist.iter().position(|index| *index == current));
        match current_pos {
            Some(pos) => {
                let pick = self.rng.index(len - 1);
                let slot = if pick >= pos { pick + 1 } else { pick };
                self.playlist.get(slot).copied()
            }
            None => {
                let slot = self.rng.index(len);
                self.playlist.get(slot).copied()
            }
        }
    }

    fn start_next_music(&mut self) -> Result<(), SynthError> {
        let Some(index) = self.pick_next_piece() else {
            self.music.stop();
            self.current_piece = None;
            self.music_active = false;
            return Ok(());
        };
        let Some(piece) = self.catalog.pieces().get(index) else {
            self.music.stop();
            self.current_piece = None;
            self.music_active = false;
            return Ok(());
        };
        self.current_piece = Some(index);
        self.music.start(Arc::clone(&piece.sequence))
    }

    fn render(&mut self, block: &mut [f32]) {
        if self.music_active
            && self.music_allowed()
            && self.music.is_finished()
            && let Err(error) = self.start_next_music()
        {
            tracing::error!(%error, "the next music piece cannot start");
            self.music_active = false;
        }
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
mod fade_tests;
#[cfg(test)]
mod tests;
