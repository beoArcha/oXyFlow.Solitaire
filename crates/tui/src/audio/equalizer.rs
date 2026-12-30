//! Five-band equalizer presets and custom band gains (`-12..=+12` dB each).

use serde::{Deserialize, Serialize};

/// Number of equalizer bands from bass to treble.
pub const EQ_BANDS: usize = 5;
/// Lowest gain per equalizer band in decibels.
pub const EQ_MIN_DB: i8 = -12;
/// Highest gain per equalizer band in decibels.
pub const EQ_MAX_DB: i8 = 12;
/// Short frequency labels shown beside the five custom band sliders.
pub const EQ_BAND_LABELS: [&str; EQ_BANDS] = ["100 Hz", "315 Hz", "1 kHz", "3.2 kHz", "10 kHz"];

const FLAT_BANDS: [i8; EQ_BANDS] = [0, 0, 0, 0, 0];
const BASS_BANDS: [i8; EQ_BANDS] = [6, 3, 0, -1, -2];
const TREBLE_BANDS: [i8; EQ_BANDS] = [-2, -1, 0, 4, 6];
const SOFT_BANDS: [i8; EQ_BANDS] = [2, 1, -2, -3, -4];

/// Named equalizer curves plus a user-tuned `Custom` curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EqualizerPreset {
    #[default]
    Flat,
    Bass,
    Treble,
    Soft,
    Custom,
}

impl EqualizerPreset {
    pub const ALL: [Self; 5] = [
        Self::Flat,
        Self::Bass,
        Self::Treble,
        Self::Soft,
        Self::Custom,
    ];

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Flat => "settings.player.eq_flat",
            Self::Bass => "settings.player.eq_bass",
            Self::Treble => "settings.player.eq_treble",
            Self::Soft => "settings.player.eq_soft",
            Self::Custom => "settings.player.eq_custom",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Flat => 0,
            Self::Bass => 1,
            Self::Treble => 2,
            Self::Soft => 3,
            Self::Custom => 4,
        }
    }

    pub const fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub const fn previous(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

/// Active equalizer preset and the remembered custom band gains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EqualizerOptions {
    pub preset: EqualizerPreset,
    pub bands: [i8; EQ_BANDS],
}

impl EqualizerOptions {
    /// All bands at 0 dB, leaving music and win pieces unchanged sample for sample.
    pub const FLAT: Self = Self {
        preset: EqualizerPreset::Flat,
        bands: FLAT_BANDS,
    };

    /// The five band gains handed to the sound engine for the current preset.
    pub fn effective_bands(self) -> [i8; EQ_BANDS] {
        match self.preset {
            EqualizerPreset::Flat => FLAT_BANDS,
            EqualizerPreset::Bass => BASS_BANDS,
            EqualizerPreset::Treble => TREBLE_BANDS,
            EqualizerPreset::Soft => SOFT_BANDS,
            EqualizerPreset::Custom => self.bands.map(clamp_db),
        }
    }

    pub fn clamped(mut self) -> Self {
        self.bands = self.bands.map(clamp_db);
        self
    }

    pub fn with_band(mut self, index: usize, db: i8) -> Self {
        if let Some(slot) = self.bands.get_mut(index) {
            *slot = clamp_db(db);
        }
        self.preset = EqualizerPreset::Custom;
        self
    }
}

impl Default for EqualizerOptions {
    fn default() -> Self {
        Self::FLAT
    }
}

pub const fn clamp_db(db: i8) -> i8 {
    if db < EQ_MIN_DB {
        EQ_MIN_DB
    } else if db > EQ_MAX_DB {
        EQ_MAX_DB
    } else {
        db
    }
}
