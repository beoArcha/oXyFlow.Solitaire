//! Tag-based audio settings and level conversion.

use std::collections::BTreeMap;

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
    pub rules: BTreeMap<String, Rule>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            style: DEFAULT_STYLE.to_owned(),
            master: MAX_LEVEL,
            fades_on_win: true,
            rules: BTreeMap::new(),
        }
    }
}

pub(crate) fn level_gain(level: u8) -> f32 {
    f32::from(level.min(MAX_LEVEL)) / PERCENT_DIVISOR
}
