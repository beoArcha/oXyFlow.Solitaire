//! Immutable preloaded audio library: styles, tags, sequences and [`Mix`] evaluation.

#[cfg(feature = "device")]
mod audible;
mod error;
mod manifest;
mod styles;

#[cfg(test)]
mod error_tests;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use oxysol_music::{Kit, Sequence};

use crate::clip::Clip;
pub use crate::clip::SoundKey;
use crate::settings::{EQ_BANDS, EQ_FLAT, Settings, clamp_equalizer, level_gain};
pub use error::LibraryError;
use manifest::{LoadedStyle, LogicalSound, SoundEntry, build_library};

/// Maximum number of `[[sound]]` entries supported in one [`Library`].
pub const MAX_SOUNDS: usize = 256;
/// Maximum number of distinct tags supported in one [`Library`].
pub const MAX_TAGS: usize = 64;

/// Input bundle passed to [`Library::load`]: manifest text, style definitions and MIDI files.
#[derive(Debug, Clone, Copy)]
pub struct Assets<'a> {
    pub manifest: &'a str,
    pub styles: &'a [StyleAsset<'a>],
    pub files: &'a [FileAsset<'a>],
}

/// One sound style folder's identifier and `style.toml` text.
#[derive(Debug, Clone, Copy)]
pub struct StyleAsset<'a> {
    pub id: &'a str,
    pub toml: &'a str,
}

/// One MIDI file keyed by its manifest `file` path (e.g. `"music/calm_001.mid"`).
#[derive(Debug, Clone, Copy)]
pub struct FileAsset<'a> {
    pub path: &'a str,
    pub bytes: &'a [u8],
}

const KIND_MUSIC: &str = "music";
const KIND_WIN: &str = "win";
const KIND_EFFECT: &str = "effect";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SoundKind {
    Music,
    Win,
    Effect,
}

impl SoundKind {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Music => KIND_MUSIC,
            Self::Win => KIND_WIN,
            Self::Effect => KIND_EFFECT,
        }
    }

    pub(crate) fn from_str(value: &str) -> Option<Self> {
        match value {
            KIND_MUSIC => Some(Self::Music),
            KIND_WIN => Some(Self::Win),
            KIND_EFFECT => Some(Self::Effect),
            _ => None,
        }
    }
}

/// Compact handle to a tag known by a [`Library`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Tag(pub(crate) u8);

/// Display identity of one loaded sound style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleInfo {
    pub id: String,
    pub name: String,
}

/// One music or win piece of a loaded library: its manifest id and title, tags (including the
/// automatic `music` or `win` tag) and length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceInfo {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
    pub length: Duration,
}

/// Fixed-size `Copy` snapshot of [`Settings`] evaluated against a [`Library`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mix {
    style: Option<u16>,
    master: f32,
    fades_on_win: bool,
    equalizer: [i8; EQ_BANDS],
    gains: [f32; MAX_SOUNDS],
    enabled: [bool; MAX_SOUNDS],
}

impl Default for Mix {
    fn default() -> Self {
        Self {
            style: None,
            master: 0.0,
            fades_on_win: true,
            equalizer: EQ_FLAT,
            gains: [0.0; MAX_SOUNDS],
            enabled: [false; MAX_SOUNDS],
        }
    }
}

impl Mix {
    pub(crate) fn style(&self) -> Option<usize> {
        self.style.map(usize::from)
    }

    pub(crate) fn master(&self) -> f32 {
        self.master
    }

    pub(crate) fn fades_on_win(&self) -> bool {
        self.fades_on_win
    }

    pub(crate) fn equalizer(&self) -> [i8; EQ_BANDS] {
        self.equalizer
    }

    pub(crate) fn is_on(&self, entry: usize) -> bool {
        self.enabled.get(entry).copied().unwrap_or(false)
    }

    pub(crate) fn gain(&self, entry: usize) -> f32 {
        self.gains.get(entry).copied().unwrap_or(0.0)
    }
}

/// Immutable, pre-parsed sound styles, MIDI sequences and tag index at one sample rate.
#[derive(Debug)]
pub struct Library {
    sample_rate: u32,
    styles: Vec<LoadedStyle>,
    style_infos: Vec<StyleInfo>,
    style_index: BTreeMap<String, usize>,
    tag_index: BTreeMap<String, Tag>,
    sounds: Vec<LogicalSound>,
    sound_index: BTreeMap<String, SoundKey>,
    entries: Vec<SoundEntry>,
    music_entries: Vec<usize>,
    pieces: Vec<PieceInfo>,
}

impl Library {
    /// Parses all styles, manifest entries and MIDI files at `sample_rate`.
    pub fn load(assets: &Assets<'_>, sample_rate: u32) -> Result<Self, LibraryError> {
        build_library(assets, sample_rate)
    }

    /// Evaluates `settings` into a fixed-size `Copy` [`Mix`] for [`crate::Engine`].
    pub fn mix(&self, settings: &Settings) -> Mix {
        let style = self
            .style_index
            .get(&settings.style)
            .and_then(|&idx| u16::try_from(idx).ok());
        let mut mix = Mix {
            style,
            master: level_gain(settings.master),
            fades_on_win: settings.fades_on_win,
            equalizer: clamp_equalizer(settings.equalizer),
            gains: [0.0; MAX_SOUNDS],
            enabled: [false; MAX_SOUNDS],
        };
        for (idx, entry) in self.entries.iter().enumerate() {
            let mut on = true;
            let mut gain = 1.0_f32;
            for tag_name in &entry.tag_names {
                if let Some(rule) = settings.rules.get(tag_name) {
                    on &= rule.on;
                    gain *= level_gain(rule.level);
                }
            }
            mix.enabled[idx] = on;
            mix.gains[idx] = gain;
        }
        mix
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn styles(&self) -> &[StyleInfo] {
        &self.style_infos
    }

    /// Every music and win piece of the library, in manifest order.
    pub fn pieces(&self) -> &[PieceInfo] {
        &self.pieces
    }

    pub fn has_style(&self, id: &str) -> bool {
        self.style_index.contains_key(id)
    }

    #[cfg(test)]
    pub(crate) fn resolves(&self, id: &str, style: &str) -> bool {
        let Some(style_idx) = self.style_index.get(style).copied() else {
            return false;
        };
        let Some(key) = self.sound(id) else {
            return false;
        };
        self.entry_for(key, style_idx).is_some()
    }

    pub fn tag(&self, name: &str) -> Option<Tag> {
        self.tag_index.get(name).copied()
    }

    pub fn sound(&self, id: &str) -> Option<SoundKey> {
        self.sound_index.get(id).copied()
    }

    /// The ids of the music pieces that have the tag `name`, in manifest order.
    pub fn music_with_tag(&self, name: &str) -> Vec<&str> {
        let Some(tag) = self.tag(name) else {
            return Vec::new();
        };
        self.music_entries
            .iter()
            .filter(|&&entry| self.entry_has_tag(entry, tag))
            .filter_map(|&entry| self.entry_id(entry))
            .collect()
    }

    /// The sound `id` cut to `longest`.
    pub fn clip(&self, id: &str, longest: Duration) -> Option<Clip> {
        Some(Clip {
            sound: self.sound(id)?,
            frames: self.frames(longest),
        })
    }

    /// The number of frames `duration` lasts at the sample rate of this library.
    pub fn frames(&self, duration: Duration) -> u32 {
        (duration.as_secs_f64() * f64::from(self.sample_rate)) as u32
    }

    pub(crate) fn kit_by_index(&self, idx: usize) -> Option<&Kit> {
        self.styles.get(idx).map(|style| &style.kit)
    }

    pub(crate) fn music_entries(&self) -> &[usize] {
        &self.music_entries
    }

    pub(crate) fn entry_id(&self, entry: usize) -> Option<&str> {
        self.entries.get(entry).map(|e| e.id.as_str())
    }

    pub(crate) fn entry_has_tag(&self, entry: usize, tag: Tag) -> bool {
        let Some(item) = self.entries.get(entry) else {
            return false;
        };
        usize::from(tag.0) < MAX_TAGS && (item.tag_mask & (1u64 << tag.0)) != 0
    }

    pub(crate) fn entry_is_effect(&self, entry: usize) -> bool {
        self.entries
            .get(entry)
            .is_some_and(|e| e.kind == SoundKind::Effect)
    }

    pub(crate) fn entry_sequence(&self, entry: usize) -> Option<Arc<Sequence>> {
        self.entries.get(entry).map(|e| Arc::clone(&e.sequence))
    }

    pub(crate) fn sound_kind(&self, key: SoundKey) -> Option<SoundKind> {
        self.sounds.get(usize::from(key.0)).map(|s| s.kind)
    }

    pub(crate) fn shared_entry(&self, key: SoundKey) -> Option<usize> {
        self.sounds
            .get(usize::from(key.0))
            .and_then(|s| s.shared_entry)
    }

    pub(crate) fn entry_for(&self, key: SoundKey, style_idx: usize) -> Option<usize> {
        match self.sound_kind(key)? {
            SoundKind::Effect => self.effect_entry(key, style_idx),
            SoundKind::Music | SoundKind::Win => self.shared_entry(key),
        }
    }

    pub(crate) fn effect_entry(&self, key: SoundKey, style_idx: usize) -> Option<usize> {
        self.sounds
            .get(usize::from(key.0))
            .and_then(|s| s.style_entries.get(style_idx))
            .copied()
            .flatten()
    }
}
