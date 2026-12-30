//! Pure, real-time-safe audio mixing engine: no device, no clock, no allocations in `apply` or
//! `fill`.

mod audition;
mod command;
mod control;
mod equalizer;
mod listen;
mod playlist;
mod render;

#[cfg(test)]
mod audition_tests;
#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod equalizer_tests;
#[cfg(test)]
mod fade_tests;
#[cfg(test)]
mod hold_tests;
#[cfg(test)]
mod listen_tests;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod seek_tests;
#[cfg(test)]
mod silence_tests;
#[cfg(test)]
mod speed_tests;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use oxysol_music::{Kit, Synth, Timbre};

pub use crate::clip::Clip;
use crate::library::{Library, Mix, Tag};
use audition::AuditionVoice;
pub use audition::{Audition, MAX_CLIPS, SeekAudition};
pub use command::Command;
use equalizer::Equalizer;
use listen::ListenVoice;
pub use listen::{Listen, ListenPlan};
use playlist::Playlist;
pub use playlist::PlaylistState;
use render::{EffectVoice, GainRamp};

/// Simultaneous effect voices; when all are busy a new effect steals round-robin.
pub const EFFECT_VOICES: usize = 8;
/// Number of mono frames rendered per internal mixing block.
const INTERNAL_BLOCK: usize = 64;
/// Linear gain trim applied to music relative to wins and effects.
const MUSIC_GAIN: f32 = 0.5;
/// Duration in seconds over which music fades out under a win, audition or hold (50 ms).
const WIN_FADE_OUT_SECONDS: f32 = 0.05;
/// Duration in seconds over which music fades back in after a win, audition or hold (100 ms).
const WIN_FADE_IN_SECONDS: f32 = 0.10;
/// Duration in seconds over which gain changes ramp smoothly without clicks (10 ms).
const GAIN_RAMP_SECONDS: f32 = 0.01;

/// Real-time audio engine: one synth for music, one for wins, one for auditions and
/// eight for effects.
pub struct Engine {
    library: Arc<Library>,
    mix: Mix,
    configured: bool,
    master_gain: GainRamp,
    gain_ramp_samples: f32,
    scene: Option<Tag>,
    music_held: bool,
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
    audition: AuditionVoice,
    listen: ListenVoice,
    effects: [EffectVoice; EFFECT_VOICES],
    next_steal: usize,
    equalizer: Equalizer,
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
            music_held: false,
            playlist: Playlist::from_state(state),
            current_music: None,
            music_gain: GainRamp::new(0.0),
            music_fade: 1.0,
            fade_out_step: 1.0 / (WIN_FADE_OUT_SECONDS * sr).max(1.0),
            fade_in_step: 1.0 / (WIN_FADE_IN_SECONDS * sr).max(1.0),
            music: Synth::new(sample_rate, initial_kit.clone()),
            win: Synth::new(sample_rate, initial_kit.clone()),
            win_entry: None,
            win_gain: GainRamp::new(0.0),
            audition: AuditionVoice::new(sample_rate, initial_kit),
            listen: ListenVoice::default(),
            effects,
            next_steal: 0,
            equalizer: Equalizer::new(sample_rate),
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
    /// counts as idle; an audition or listen, and music that it, a win or a hold holds back or
    /// fades out, does not. Music a hold has fully faded out counts as idle unless something else
    /// sounds.
    pub fn is_silent(&self) -> bool {
        if self.master_gain.is_settled_zero() {
            return true;
        }
        let music_active = self.music_active();
        let win_active = !self.win.is_finished() && !self.win_gain.is_settled_zero();
        let effects_active = self
            .effects
            .iter()
            .any(|voice| !voice.synth.is_finished() && !voice.gain.is_settled_zero());
        !music_active
            && !win_active
            && !effects_active
            && !self.audition.is_active()
            && !self.listen_active()
    }

    pub fn apply(&mut self, command: Command) {
        match command {
            Command::Configure(mix) => self.configure(mix),
            Command::Scene(scene) => self.set_scene(scene),
            Command::HoldMusic(held) => self.set_music_held(held),
            Command::Play(key) => self.play(key),
            Command::Stop(tag) => self.stop_tag(tag),
            Command::Audition(audition) => self.start_audition(audition),
            Command::SeekAudition(seek) => self.seek_audition(seek),
            Command::AuditionSpeed(percent) => self.set_audition_speed(percent),
            Command::Listen(listen) => self.start_listen(listen),
            Command::EndAudition => {
                self.audition.end();
                self.end_listen();
            }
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
            self.equalizer.snap(mix.equalizer());
        } else {
            self.master_gain
                .ramp_to(mix.master(), self.gain_ramp_samples);
            self.equalizer.set_targets(mix.equalizer());
        }
        let Some(style_idx) = mix.style() else {
            self.silence_all();
            return;
        };
        if prev_style != Some(style_idx) {
            self.apply_style(style_idx);
        }
        self.prune_disabled_voices();
        self.follow_audition_level();
        self.playlist.rebuild(&self.library, &self.mix, self.scene);
        if self.listen_active() {
            self.follow_listen_level();
            return;
        }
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
        if self.listen_active() {
            return;
        }
        if self.playlist.len() == 0 {
            self.stop_music();
        } else if !self.current_music_in_playlist() {
            self.start_next_music();
        }
    }

    fn stop_music(&mut self) {
        self.music.stop();
        self.current_music = None;
    }

    pub(super) fn stop_win(&mut self) {
        self.win.stop();
        self.win_entry = None;
    }

    fn set_music_held(&mut self, held: bool) {
        self.music_held = held;
    }

    fn music_suppressed(&self) -> bool {
        self.audition.is_active() || (self.music_held && !self.listen_active())
    }

    fn music_active(&self) -> bool {
        if self.music_gain.is_settled_zero() {
            return false;
        }
        if self.music_held && !self.listen_active() && self.music_fade <= 0.0 {
            return false;
        }
        !self.music.is_finished() || (self.current_music.is_some() && self.playlist.len() > 0)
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
        if self.music_suppressed() {
            self.music_fade = 0.0;
        }
        if was_finished {
            self.music_gain.snap(target_gain);
        } else {
            self.music_gain.ramp_to(target_gain, self.gain_ramp_samples);
        }
    }
}
