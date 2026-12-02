//! Pure, real-time-safe audio mixing engine: no device, no clock, no allocations in `apply` or
//! `fill`.

mod control;
mod playlist;
mod render;

#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod fade_tests;
#[cfg(test)]
mod silence_tests;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use oxysol_music::{Kit, Synth, Timbre};

use crate::library::{Library, Mix, SoundKey, SoundKind, Tag};
use playlist::Playlist;
pub use playlist::PlaylistState;
use render::{EffectVoice, GainRamp};

/// Simultaneous effect voices; when all are busy a new effect steals round-robin.
pub const EFFECT_VOICES: usize = 8;
const INTERNAL_BLOCK: usize = 64;
const MUSIC_GAIN: f32 = 0.5;
const WIN_FADE_OUT_SECONDS: f32 = 0.05;
const WIN_FADE_IN_SECONDS: f32 = 0.10;
const GAIN_RAMP_SECONDS: f32 = 0.01;

/// Copy-only control command processed by [`Engine::apply`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "Command must stay Copy for allocation-free real-time delivery; boxing Mix would allocate"
)]
pub enum Command {
    Configure(Mix),
    Scene(Option<Tag>),
    Play(SoundKey),
    Stop(Tag),
}

/// Real-time audio engine: one synth for music, one for wins and eight for effects.
pub struct Engine {
    library: Arc<Library>,
    mix: Mix,
    configured: bool,
    master_gain: GainRamp,
    gain_ramp_samples: f32,
    scene: Option<Tag>,
    playlist: Playlist,
    current_music: Option<usize>,
    music_gain: GainRamp,
    music_fade: f32,
    fade_out_step: f32,
    fade_in_step: f32,
    music: Synth,
    win: Synth,
    win_entry: Option<usize>,
    win_gain: GainRamp,
    effects: [EffectVoice; EFFECT_VOICES],
    next_steal: usize,
    scratch: [f32; INTERNAL_BLOCK],
}

impl Engine {
    /// Creates an engine for `library` with playlist RNG seeded by `music_seed`. Starts silent
    /// until [`Command::Configure`] and [`Command::Scene`] are applied.
    pub fn new(library: Arc<Library>, music_seed: u64) -> Self {
        Self::with_playlist_state(library, PlaylistState::new(music_seed))
    }

    /// Creates an engine for `library` restoring a previous [`PlaylistState`]. Starts silent until
    /// [`Command::Configure`] and [`Command::Scene`] are applied.
    pub fn with_playlist_state(library: Arc<Library>, state: PlaylistState) -> Self {
        let sample_rate = library.sample_rate();
        let sr = sample_rate as f32;
        let initial_kit = library
            .kit_by_index(0)
            .cloned()
            .unwrap_or_else(|| Kit::uniform(Timbre::default()));
        let effects = std::array::from_fn(|_| EffectVoice::new(sample_rate, initial_kit.clone()));
        Self {
            library,
            mix: Mix::default(),
            configured: false,
            master_gain: GainRamp::new(0.0),
            gain_ramp_samples: (GAIN_RAMP_SECONDS * sr).max(1.0),
            scene: None,
            playlist: Playlist::from_state(state),
            current_music: None,
            music_gain: GainRamp::new(0.0),
            music_fade: 1.0,
            fade_out_step: 1.0 / (WIN_FADE_OUT_SECONDS * sr).max(1.0),
            fade_in_step: 1.0 / (WIN_FADE_IN_SECONDS * sr).max(1.0),
            music: Synth::new(sample_rate, initial_kit.clone()),
            win: Synth::new(sample_rate, initial_kit),
            win_entry: None,
            win_gain: GainRamp::new(0.0),
            effects,
            next_steal: 0,
            scratch: [0.0; INTERNAL_BLOCK],
        }
    }

    /// Snapshot of the playlist RNG and last-picked piece per scene tag.
    pub fn playlist_state(&self) -> PlaylistState {
        self.playlist.state()
    }

    #[cfg(feature = "device")]
    pub(crate) fn playlist_epoch(&self) -> u64 {
        self.playlist.epoch()
    }

    /// True when nothing can be heard now or later without a new command. A voice at gain zero
    /// counts as idle; music that a win holds back or fades out does not.
    pub fn is_silent(&self) -> bool {
        if self.master_gain.is_settled_zero() {
            return true;
        }
        let music_active = !self.music_gain.is_settled_zero()
            && (!self.music.is_finished()
                || (self.current_music.is_some() && self.playlist.len() > 0));
        let win_active = !self.win.is_finished() && !self.win_gain.is_settled_zero();
        let effects_active = self
            .effects
            .iter()
            .any(|voice| !voice.synth.is_finished() && !voice.gain.is_settled_zero());
        !music_active && !win_active && !effects_active
    }

    pub fn apply(&mut self, command: Command) {
        match command {
            Command::Configure(mix) => self.configure(mix),
            Command::Scene(scene) => self.set_scene(scene),
            Command::Play(key) => self.play(key),
            Command::Stop(tag) => self.stop_tag(tag),
        }
    }

    pub fn fill(&mut self, out: &mut [f32]) {
        for block in out.chunks_mut(INTERNAL_BLOCK) {
            self.render_block(block);
        }
    }

    /// Manifest id of the currently selected music piece, if any.
    pub fn current_music(&self) -> Option<&str> {
        self.current_music
            .and_then(|entry| self.library.entry_id(entry))
    }

    /// True while the dedicated win synthesizer is sounding.
    pub fn is_win_playing(&self) -> bool {
        !self.win.is_finished()
    }

    fn configure(&mut self, mix: Mix) {
        let prev_style = self.mix.style();
        let was_allowed = self.playlist.len() > 0 && prev_style.is_some();
        self.mix = mix;
        if !self.configured {
            self.configured = true;
            self.master_gain.snap(mix.master());
        } else {
            self.master_gain
                .ramp_to(mix.master(), self.gain_ramp_samples);
        }
        let Some(style_idx) = mix.style() else {
            self.silence_all();
            return;
        };
        if prev_style != Some(style_idx) {
            self.apply_style(style_idx);
        }
        self.prune_disabled_voices();
        self.playlist.rebuild(&self.library, &self.mix, self.scene);
        let now_allowed = self.playlist.len() > 0;
        if !now_allowed {
            self.stop_music();
        } else if !was_allowed {
            self.start_next_music();
        } else if let Some(entry) = self.current_music {
            if self.playlist.contains(entry) {
                self.music_gain
                    .ramp_to(MUSIC_GAIN * self.mix.gain(entry), self.gain_ramp_samples);
            } else {
                self.start_next_music();
            }
        }
    }

    fn set_scene(&mut self, scene: Option<Tag>) {
        if self.scene == scene {
            return;
        }
        self.scene = scene;
        if self.mix.style().is_none() {
            self.playlist.clear();
            self.stop_music();
            return;
        }
        self.playlist.rebuild(&self.library, &self.mix, self.scene);
        if self.playlist.len() == 0 {
            self.stop_music();
        } else if !self.current_music_in_playlist() {
            self.start_next_music();
        }
    }

    fn play(&mut self, key: SoundKey) {
        let Some(style_idx) = self.mix.style() else {
            return;
        };
        let Some(kind) = self.library.sound_kind(key) else {
            return;
        };
        match kind {
            SoundKind::Music => {}
            SoundKind::Win => self.play_win(key),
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

    fn stop_music(&mut self) {
        self.music.stop();
        self.current_music = None;
    }

    fn current_music_in_playlist(&self) -> bool {
        self.current_music
            .is_some_and(|entry| self.playlist.contains(entry))
    }

    fn start_next_music(&mut self) {
        let Some(entry) = self.playlist.pick_next(self.scene) else {
            self.stop_music();
            return;
        };
        let Some(seq) = self.library.entry_sequence(entry) else {
            self.stop_music();
            return;
        };
        let target_gain = MUSIC_GAIN * self.mix.gain(entry);
        let was_finished = self.music.is_finished();
        if self.music.start(seq).is_err() {
            self.stop_music();
            return;
        }
        self.current_music = Some(entry);
        if was_finished {
            self.music_gain.snap(target_gain);
        } else {
            self.music_gain.ramp_to(target_gain, self.gain_ramp_samples);
        }
    }
}
