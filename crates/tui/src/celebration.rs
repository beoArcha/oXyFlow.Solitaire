//! Win celebration ids, their registry (static frames and caption keys),
//! and the random picker backed by its own entertainment RNG.

mod picker;
mod playback;
#[cfg(test)]
mod playback_tests;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::settings::CelebrationFamily;

pub use picker::CelebrationPicker;
pub use playback::{FRAME_STEP, MAX_DURATION, duration, frame_at};

/// One of the four win celebrations shared by visuals and audio (decision T-55).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CelebrationId {
    #[default]
    DrumRoll1,
    DrumRoll2,
    Trumpets1,
    Trumpets2,
}

impl CelebrationId {
    /// Every celebration id in registry order.
    pub const ALL: [Self; 4] = [
        Self::DrumRoll1,
        Self::DrumRoll2,
        Self::Trumpets1,
        Self::Trumpets2,
    ];

    /// The celebration family that controls whether this id is allowed by settings.
    pub const fn family(self) -> CelebrationFamily {
        match self {
            Self::DrumRoll1 | Self::DrumRoll2 => CelebrationFamily::DrumRoll,
            Self::Trumpets1 | Self::Trumpets2 => CelebrationFamily::Trumpets,
        }
    }

    /// Stable snake-case identifier shared by the registry, captions and sound ids.
    pub const fn id(self) -> &'static str {
        match self {
            Self::DrumRoll1 => "drum_roll_1",
            Self::DrumRoll2 => "drum_roll_2",
            Self::Trumpets1 => "trumpets_1",
            Self::Trumpets2 => "trumpets_2",
        }
    }

    /// Zero-based slot in [`Self::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Self::DrumRoll1 => 0,
            Self::DrumRoll2 => 1,
            Self::Trumpets1 => 2,
            Self::Trumpets2 => 3,
        }
    }

    /// Parses a stable snake-case identifier.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|entry| entry.id() == id)
    }
}

/// One text frame of a win celebration, in Unicode (WGL4) and plain ASCII with identical line widths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CelebrationFrame {
    pub unicode: &'static [&'static str],
    pub ascii: &'static [&'static str],
}

impl CelebrationFrame {
    /// The lines for `unicode` mode or plain ASCII mode.
    pub const fn lines(&self, unicode: bool) -> &'static [&'static str] {
        if unicode { self.unicode } else { self.ascii }
    }
}

/// Everything the win dialog looks up for a [`CelebrationId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CelebrationSpec {
    pub id: CelebrationId,
    pub caption_key: &'static str,
    pub frames: &'static [CelebrationFrame],
}

impl CelebrationSpec {
    /// The static frame shown when animations are off, reduced motion is active, or once
    /// playback ends.
    pub const fn static_frame(&self) -> &'static CelebrationFrame {
        match self.frames.last() {
            Some(frame) => frame,
            None => &PLACEHOLDER_FRAME,
        }
    }

    /// Zero-based index of [`Self::static_frame`].
    pub const fn static_index(&self) -> usize {
        self.frames.len().saturating_sub(1)
    }

    /// The frame at `index`, falling back to [`Self::static_frame`] if out of bounds.
    pub fn frame(&self, index: usize) -> &'static CelebrationFrame {
        self.frames
            .get(index)
            .unwrap_or_else(|| self.static_frame())
    }
}

const PLACEHOLDER_FRAME: CelebrationFrame = CelebrationFrame {
    unicode: &[
        "·   *   ·",
        "•  \\  │  /  •",
        "· ── ★ · ★ ── ·",
        "•  /  │  \\  •",
        "·   *   ·",
    ],
    ascii: &[
        ".   *   .",
        "o  \\  |  /  o",
        ". -- * . * -- .",
        "o  /  |  \\  o",
        ".   *   .",
    ],
};

const PLACEHOLDER_FRAMES: [CelebrationFrame; 1] = [PLACEHOLDER_FRAME];

const REGISTRY: [CelebrationSpec; 4] = [
    CelebrationSpec {
        id: CelebrationId::DrumRoll1,
        caption_key: "common.celebration.drum_roll_1",
        frames: &PLACEHOLDER_FRAMES,
    },
    CelebrationSpec {
        id: CelebrationId::DrumRoll2,
        caption_key: "common.celebration.drum_roll_2",
        frames: &PLACEHOLDER_FRAMES,
    },
    CelebrationSpec {
        id: CelebrationId::Trumpets1,
        caption_key: "common.celebration.trumpets_1",
        frames: &PLACEHOLDER_FRAMES,
    },
    CelebrationSpec {
        id: CelebrationId::Trumpets2,
        caption_key: "common.celebration.trumpets_2",
        frames: &PLACEHOLDER_FRAMES,
    },
];

/// Returns the registry entry for `id`.
pub const fn spec(id: CelebrationId) -> &'static CelebrationSpec {
    &REGISTRY[id.index()]
}
