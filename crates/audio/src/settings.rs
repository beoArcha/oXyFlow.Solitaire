//! Tag-based audio settings and level conversion.

use std::collections::BTreeMap;

/// Number of equalizer bands from bass to treble.
pub const EQ_BANDS: usize = 5;
/// Lowest gain per equalizer band in decibels.
pub const EQ_MIN_DB: i8 = -12;
/// Highest gain per equalizer band in decibels.
pub const EQ_MAX_DB: i8 = 12;
/// Corner (for outer shelves) and center (for middle bands) frequencies in hertz.
pub const EQ_FREQUENCIES_HZ: [u32; EQ_BANDS] = [100, 315, 1_000, 3_150, 10_000];
/// Flat equalizer gains: all bands at 0 dB, leaving the signal untouched sample for sample.
pub const EQ_FLAT: [i8; EQ_BANDS] = [0; EQ_BANDS];

/// Maximum percentage level for master volume and tag rules (`0..=100`).
pub const MAX_LEVEL: u8 = 100;
/// Divisor converting integer percentage levels (`0..=100`) to linear gain (`0.0..=1.0`).
const PERCENT_DIVISOR: f32 = 100.0;
/// Default sound style identifier used by [`Settings::default`].
const DEFAULT_STYLE: &str = "default";

/// Enable switch and percentage level (`0..=100`) for one sound tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    pub on: bool,
    pub level: u8,
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            on: true,
            level: MAX_LEVEL,
        }
    }
}

/// Caller-facing audio configuration; translated into a fixed-size [`crate::Mix`] by
/// [`crate::Library::mix`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub style: String,
    pub master: u8,
    pub fades_on_win: bool,
    pub equalizer: [i8; EQ_BANDS],
    pub rules: BTreeMap<String, Rule>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            style: DEFAULT_STYLE.to_owned(),
            master: MAX_LEVEL,
            fades_on_win: true,
            equalizer: EQ_FLAT,
            rules: BTreeMap::new(),
        }
    }
}

/// Clamps each equalizer band gain into [`EQ_MIN_DB`]..=[`EQ_MAX_DB`].
pub fn clamp_equalizer(gains: [i8; EQ_BANDS]) -> [i8; EQ_BANDS] {
    gains.map(|db| db.clamp(EQ_MIN_DB, EQ_MAX_DB))
}

pub(crate) fn level_gain(level: u8) -> f32 {
    f32::from(level.min(MAX_LEVEL)) / PERCENT_DIVISOR
}
