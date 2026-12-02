//! Pure, real-time-safe audio mixing engine: no device, no clock, no allocations in `apply` or
//! `fill`.

mod playlist;
mod render;

#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use oxysol_music::{Kit, Synth, Timbre};

use crate::library::{Library, Mix, SoundKey, SoundKind, Tag};
use playlist::Playlist;
use render::EffectVoice;

/// Simultaneous effect voices; a new effect steals the oldest busy voice when all are active.
pub const EFFECT_VOICES: usize = 8;
/// Maximum frames rendered per internal mixing block.
pub const BLOCK_FRAMES: usize = 512;
const MUSIC_GAIN: f32 = 0.5;
const WIN_FADE_OUT_SECONDS: f32 = 0.05;
const WIN_FADE_IN_SECONDS: f32 = 0.10;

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
    scene: Option<Tag>,
    playlist: Playlist,
    current_music: Option<usize>,
    music_active: bool,
    music_stopped: bool,
    music_fade: f32,
    music_samples: u64,
    fade_out_step: f32,
    fade_in_step: f32,
    music: Synth,
    win: Synth,
    win_entry: Option<usize>,
    effects: [EffectVoice; EFFECT_VOICES],
    next_steal: usize,
    scratch: [f32; BLOCK_FRAMES],
}

impl Engine {
    /// Creates an engine for `library` with playlist RNG seeded by `music_seed`. Starts silent
    /// until [`Command::Configure`] and [`Command::Scene`] are applied.
    pub fn new(library: Arc<Library>, music_seed: u64) -> Self {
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
            scene: None,
            playlist: Playlist::new(music_seed),
            current_music: None,
            music_active: false,
            music_stopped: false,
            music_fade: 1.0,
            music_samples: 0,
            fade_out_step: 1.0 / (WIN_FADE_OUT_SECONDS * sr).max(1.0),
            fade_in_step: 1.0 / (WIN_FADE_IN_SECONDS * sr).max(1.0),
            music: Synth::new(sample_rate, initial_kit.clone()),
            win: Synth::new(sample_rate, initial_kit),
            win_entry: None,
            effects,
            next_steal: 0,
            scratch: [0.0; BLOCK_FRAMES],
        }
    }

    /// Applies one command immediately without allocating, freeing, locking or logging.
    pub fn apply(&mut self, command: Command) {
        match command {
            Command::Configure(mix) => self.configure(mix),
            Command::Scene(scene) => self.set_scene(scene),
            Command::Play(key) => self.play(key),
            Command::Stop(tag) => self.stop_tag(tag),
        }
    }

    /// Overwrites `out` with mixed mono samples in `[-1, 1]`. Never allocates, frees or locks.
    pub fn fill(&mut self, out: &mut [f32]) {
        for block in out.chunks_mut(BLOCK_FRAMES) {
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

    /// True while music playback is active.
    pub fn is_music_playing(&self) -> bool {
        self.music_active && !self.music.is_finished()
    }

    /// Number of samples the current music piece has advanced so far.
    pub fn music_samples_advanced(&self) -> u64 {
        self.music_samples
    }

    fn configure(&mut self, mix: Mix) {
        let prev_style = self.mix.style();
        let was_allowed = self.playlist.len() > 0 && prev_style.is_some();
        self.mix = mix;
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
            self.music_stopped = false;
        } else if !was_allowed {
            self.music_stopped = false;
            self.music_active = true;
            self.start_next_music();
        } else if self.music_active && !self.current_music_in_playlist() {
            self.start_next_music();
        }
    }

    fn set_scene(&mut self, scene: Option<Tag>) {
        if self.scene == scene {
            return;
        }
        self.scene = scene;
        self.music_stopped = false;
        if self.mix.style().is_none() {
            self.playlist.clear();
            self.stop_music();
            return;
        }
        self.playlist.rebuild(&self.library, &self.mix, self.scene);
        if self.playlist.len() == 0 {
            self.stop_music();
        } else if !self.music_active || !self.current_music_in_playlist() {
            self.music_active = true;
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
            voice.key = Some(key);
            voice.entry = Some(entry);
        }
    }

    fn stop_tag(&mut self, tag: Tag) {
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
            self.music_stopped = true;
        }
    }

    fn apply_style(&mut self, style_idx: usize) {
        if let Some(kit) = self.library.kit_by_index(style_idx) {
            self.music.set_kit(kit.clone());
            self.win.set_kit(kit.clone());
            for voice in &mut self.effects {
                voice.synth.set_kit(kit.clone());
            }
        }
        for voice in &mut self.effects {
            let Some(key) = voice.key else {
                continue;
            };
            match self.library.effect_entry(key, style_idx) {
                Some(entry) => voice.entry = Some(entry),
                None => voice.stop(),
            }
        }
    }

    fn prune_disabled_voices(&mut self) {
        for voice in &mut self.effects {
            if voice.entry.is_some_and(|entry| !self.mix.is_on(entry)) {
                voice.stop();
            }
        }
        if self.win_entry.is_some_and(|entry| !self.mix.is_on(entry)) {
            self.win.stop();
            self.win_entry = None;
        }
    }

    fn silence_all(&mut self) {
        self.playlist.clear();
        self.stop_music();
        self.win.stop();
        self.win_entry = None;
        for voice in &mut self.effects {
            voice.stop();
        }
    }

    fn stop_music(&mut self) {
        self.music.stop();
        self.current_music = None;
        self.music_active = false;
        self.music_samples = 0;
        self.music_fade = 1.0;
        self.playlist.clear_current();
    }

    fn current_music_in_playlist(&self) -> bool {
        self.current_music
            .is_some_and(|entry| self.playlist.contains(entry))
    }

    fn start_next_music(&mut self) {
        let Some(entry) = self.playlist.pick_next() else {
            self.stop_music();
            return;
        };
        let Some(seq) = self.library.entry_sequence(entry) else {
            self.stop_music();
            return;
        };
        if self.music.start(seq).is_err() {
            self.stop_music();
            return;
        }
        self.current_music = Some(entry);
        self.music_samples = 0;
        self.music_fade = if self.mix.fades_on_win() && !self.win.is_finished() {
            0.0
        } else {
            1.0
        };
    }

    fn next_effect_slot(&mut self) -> usize {
        if let Some(idx) = self.effects.iter().position(|v| v.synth.is_finished()) {
            return idx;
        }
        let idx = self.next_steal;
        self.next_steal = (idx + 1) % EFFECT_VOICES;
        idx
    }
}
