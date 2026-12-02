//! Win celebration ids, their registry (static frames, caption keys and shared win sound files),
//! and the random picker backed by its own entertainment RNG.

mod picker;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::settings::CelebrationFamily;

pub use picker::CelebrationPicker;

/// One of the seven win celebrations shared by visuals and audio (decision T-54).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CelebrationId {
    #[default]
    Fireworks1,
    Fireworks2,
    Fireworks3,
    DrumRoll1,
    DrumRoll2,
    Trumpets1,
    Trumpets2,
}

impl CelebrationId {
    /// Every celebration id in registry order.
    pub const ALL: [Self; 7] = [
        Self::Fireworks1,
        Self::Fireworks2,
        Self::Fireworks3,
        Self::DrumRoll1,
        Self::DrumRoll2,
        Self::Trumpets1,
        Self::Trumpets2,
    ];

    /// The celebration family that controls whether this id is allowed by settings.
    pub const fn family(self) -> CelebrationFamily {
        match self {
            Self::Fireworks1 | Self::Fireworks2 | Self::Fireworks3 => CelebrationFamily::Fireworks,
            Self::DrumRoll1 | Self::DrumRoll2 => CelebrationFamily::DrumRoll,
            Self::Trumpets1 | Self::Trumpets2 => CelebrationFamily::Trumpets,
        }
    }

    /// Stable snake-case identifier shared by the registry, captions and sound files.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Fireworks1 => "fireworks_1",
            Self::Fireworks2 => "fireworks_2",
            Self::Fireworks3 => "fireworks_3",
            Self::DrumRoll1 => "drum_roll_1",
            Self::DrumRoll2 => "drum_roll_2",
            Self::Trumpets1 => "trumpets_1",
            Self::Trumpets2 => "trumpets_2",
        }
    }

    /// Zero-based slot in [`Self::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Self::Fireworks1 => 0,
            Self::Fireworks2 => 1,
            Self::Fireworks3 => 2,
            Self::DrumRoll1 => 3,
            Self::DrumRoll2 => 4,
            Self::Trumpets1 => 5,
            Self::Trumpets2 => 6,
        }
    }

    /// Parses a stable snake-case identifier.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|entry| entry.id() == id)
    }

    /// The shared MIDI file name under `assets/audio/win/`.
    pub const fn sound_file(self) -> &'static str {
        match self {
            Self::Fireworks1 => "fireworks_1.mid",
            Self::Fireworks2 => "fireworks_2.mid",
            Self::Fireworks3 => "fireworks_3.mid",
            Self::DrumRoll1 => "drum_roll_1.mid",
            Self::DrumRoll2 => "drum_roll_2.mid",
            Self::Trumpets1 => "trumpets_1.mid",
            Self::Trumpets2 => "trumpets_2.mid",
        }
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

/// Everything the win dialog and audio layer look up for a [`CelebrationId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CelebrationSpec {
    pub id: CelebrationId,
    pub caption_key: &'static str,
    pub sound_file: &'static str,
    pub frames: &'static [CelebrationFrame],
}

impl CelebrationSpec {
    /// The static frame shown when animations are off, reduced motion is active, or before
    /// frame playback is added.
    pub const fn static_frame(&self) -> &'static CelebrationFrame {
        match self.frames.last() {
            Some(frame) => frame,
            None => &PLACEHOLDER_FRAME,
        }
    }
}

/// Placeholder sound file used when an id has not yet received its own score.
pub const PLACEHOLDER_SOUND_FILE: &str = "fireworks_1.mid";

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

const REGISTRY: [CelebrationSpec; 7] = [
    CelebrationSpec {
        id: CelebrationId::Fireworks1,
        caption_key: "common.celebration.fireworks_1",
        sound_file: "fireworks_1.mid",
        frames: &PLACEHOLDER_FRAMES,
    },
    CelebrationSpec {
        id: CelebrationId::Fireworks2,
        caption_key: "common.celebration.fireworks_2",
        sound_file: "fireworks_2.mid",
        frames: &PLACEHOLDER_FRAMES,
    },
    CelebrationSpec {
        id: CelebrationId::Fireworks3,
        caption_key: "common.celebration.fireworks_3",
        sound_file: "fireworks_3.mid",
        frames: &PLACEHOLDER_FRAMES,
    },
    CelebrationSpec {
        id: CelebrationId::DrumRoll1,
        caption_key: "common.celebration.drum_roll_1",
        sound_file: "drum_roll_1.mid",
        frames: &PLACEHOLDER_FRAMES,
    },
    CelebrationSpec {
        id: CelebrationId::DrumRoll2,
        caption_key: "common.celebration.drum_roll_2",
        sound_file: "drum_roll_2.mid",
        frames: &PLACEHOLDER_FRAMES,
    },
    CelebrationSpec {
        id: CelebrationId::Trumpets1,
        caption_key: "common.celebration.trumpets_1",
        sound_file: "trumpets_1.mid",
        frames: &PLACEHOLDER_FRAMES,
    },
    CelebrationSpec {
        id: CelebrationId::Trumpets2,
        caption_key: "common.celebration.trumpets_2",
        sound_file: "trumpets_2.mid",
        frames: &PLACEHOLDER_FRAMES,
    },
];

/// Returns the registry entry for `id`.
pub const fn spec(id: CelebrationId) -> &'static CelebrationSpec {
    &REGISTRY[id.index()]
}
