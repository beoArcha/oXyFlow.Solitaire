//! Win celebration ids, their registry (frames and caption keys),
//! and the random picker backed by its own entertainment RNG.

#[cfg(test)]
mod carnival_tests;
#[cfg(test)]
mod dialog_tests;
mod drums;
mod eve_of_yule;
mod family;
mod fireworks;
mod fireworks_eve;
mod make_room;
mod marigold_avenue;
mod masks_off;
#[cfg(test)]
mod opening_tests;
mod paper_lanterns;
mod picker;
mod playback;
#[cfg(test)]
mod playback_tests;
mod scene;
mod skaters_pond;
#[cfg(test)]
mod snapshot_tests;
mod snowman_bow;
mod stage;
mod street_light;
#[cfg(test)]
mod tests;
mod trumpets;
#[cfg(test)]
mod valentine_tests;
mod valley_post;
#[cfg(test)]
mod winter_tests;

use serde::{Deserialize, Serialize};

use self::fireworks::FIREWORKS;

pub use family::{CelebrationFamilies, CelebrationFamily};
pub use picker::CelebrationPicker;
pub use playback::Pace;
#[cfg(any(test, feature = "dev"))]
pub use playback::duration;
#[cfg(test)]
pub use playback::{FRAME_STEP, MAX_DURATION, frame_at};
pub use scene::SceneArea;

/// Metadata for one win celebration, used by developer tools.
#[cfg(feature = "dev")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CelebrationInfo {
    pub id: CelebrationId,
    pub family: CelebrationFamily,
    pub caption_key: &'static str,
    pub frames: usize,
    pub duration_ms: u64,
}

/// Returns developer metadata for `id` from [`CelebrationId`] and its registry entry.
#[cfg(feature = "dev")]
pub fn celebration_info(id: CelebrationId) -> CelebrationInfo {
    let entry = spec(id);
    let frames = entry.frames.len();
    let duration_ms = u64::try_from(entry.pace.duration(frames).as_millis()).unwrap_or(u64::MAX);
    CelebrationInfo {
        id,
        family: id.family(),
        caption_key: entry.caption_key,
        frames,
        duration_ms,
    }
}

/// One of the win celebrations shared by visuals and audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CelebrationId {
    #[default]
    DrumRoll1,
    DrumRoll2,
    Trumpets1,
    Trumpets2,
    FireworksEve,
    EveOfYule,
    SnowmanBow,
    SkatersPond,
    MarigoldAvenue,
    MakeRoom,
    PaperLanterns,
    MasksOff,
    StreetLight,
    ValleyPost,
}

impl CelebrationId {
    /// Every celebration id in registry order.
    pub const ALL: [Self; 14] = [
        Self::DrumRoll1,
        Self::DrumRoll2,
        Self::Trumpets1,
        Self::Trumpets2,
        Self::FireworksEve,
        Self::EveOfYule,
        Self::SnowmanBow,
        Self::SkatersPond,
        Self::MarigoldAvenue,
        Self::MakeRoom,
        Self::PaperLanterns,
        Self::MasksOff,
        Self::StreetLight,
        Self::ValleyPost,
    ];

    /// The celebration family that controls whether this id is allowed by settings.
    pub const fn family(self) -> CelebrationFamily {
        match self {
            Self::DrumRoll1 | Self::DrumRoll2 => CelebrationFamily::DrumRoll,
            Self::Trumpets1 | Self::Trumpets2 => CelebrationFamily::Trumpets,
            Self::FireworksEve | Self::EveOfYule | Self::SnowmanBow | Self::SkatersPond => {
                CelebrationFamily::WinterHolidays
            }
            Self::MarigoldAvenue | Self::MakeRoom | Self::PaperLanterns | Self::MasksOff => {
                CelebrationFamily::Carnival
            }
            Self::StreetLight | Self::ValleyPost => CelebrationFamily::ValentinesDay,
        }
    }

    /// Stable snake-case identifier shared by the registry, captions and sound ids.
    pub const fn id(self) -> &'static str {
        match self {
            Self::DrumRoll1 => "drum_roll_1",
            Self::DrumRoll2 => "drum_roll_2",
            Self::Trumpets1 => "trumpets_1",
            Self::Trumpets2 => "trumpets_2",
            Self::FireworksEve => "fireworks_eve",
            Self::EveOfYule => "eve_of_yule",
            Self::SnowmanBow => "snowman_bow",
            Self::SkatersPond => "skaters_pond",
            Self::MarigoldAvenue => "marigold_avenue",
            Self::MakeRoom => "make_room",
            Self::PaperLanterns => "paper_lanterns",
            Self::MasksOff => "masks_off",
            Self::StreetLight => "street_light",
            Self::ValleyPost => "valley_post",
        }
    }

    /// Zero-based slot in [`Self::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Self::DrumRoll1 => 0,
            Self::DrumRoll2 => 1,
            Self::Trumpets1 => 2,
            Self::Trumpets2 => 3,
            Self::FireworksEve => 4,
            Self::EveOfYule => 5,
            Self::SnowmanBow => 6,
            Self::SkatersPond => 7,
            Self::MarigoldAvenue => 8,
            Self::MakeRoom => 9,
            Self::PaperLanterns => 10,
            Self::MasksOff => 11,
            Self::StreetLight => 12,
            Self::ValleyPost => 13,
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
    /// Later areas lie over earlier ones.
    pub areas: &'static [SceneArea],
    pub pace: Pace,
}

impl CelebrationSpec {
    /// The static frame shown when animations are off, reduced motion is active, or once
    /// playback ends.
    pub const fn static_frame(&self) -> &'static CelebrationFrame {
        match self.frames.last() {
            Some(frame) => frame,
            None => &fireworks::FULL_BURST,
        }
    }

    /// Zero-based index of [`Self::static_frame`].
    #[cfg(test)]
    pub const fn static_index(&self) -> usize {
        self.frames.len().saturating_sub(1)
    }
}

/// Puts `opening` before `rest`; `TOTAL` is the length of both.
const fn opening_then<const OPENING: usize, const REST: usize, const TOTAL: usize>(
    opening: &[CelebrationFrame; OPENING],
    rest: &[CelebrationFrame; REST],
) -> [CelebrationFrame; TOTAL] {
    let mut frames = [fireworks::FULL_BURST; TOTAL];
    let mut index = 0;
    while index < TOTAL {
        frames[index] = if index < OPENING {
            opening[index]
        } else {
            rest[index - OPENING]
        };
        index += 1;
    }
    frames
}

const DRUM_ROLL_1: [CelebrationFrame; drums::FULL_TABLE.len() + FIREWORKS.len()] =
    opening_then(&drums::FULL_TABLE, &FIREWORKS);
const DRUM_ROLL_2: [CelebrationFrame; drums::LAST_CARD_HOME.len() + FIREWORKS.len()] =
    opening_then(&drums::LAST_CARD_HOME, &FIREWORKS);
const TRUMPETS_1: [CelebrationFrame; trumpets::KINGS_IN_ORDER.len() + FIREWORKS.len()] =
    opening_then(&trumpets::KINGS_IN_ORDER, &FIREWORKS);
const TRUMPETS_2: [CelebrationFrame; trumpets::ROYAL_FINISH.len() + FIREWORKS.len()] =
    opening_then(&trumpets::ROYAL_FINISH, &FIREWORKS);

const FIREWORKS_EVE: [CelebrationFrame;
    fireworks_eve::LAST_SECONDS.len() + fireworks_eve::BURSTS.len()] =
    opening_then(&fireworks_eve::LAST_SECONDS, &fireworks_eve::BURSTS);
const EVE_OF_YULE: [CelebrationFrame; eve_of_yule::SNOWFALL.len() + eve_of_yule::FIREWORKS.len()] =
    opening_then(&eve_of_yule::SNOWFALL, &eve_of_yule::FIREWORKS);
const SNOWMAN_BOW: [CelebrationFrame; snowman_bow::BUILD.len() + snowman_bow::BOW.len()] =
    opening_then(&snowman_bow::BUILD, &snowman_bow::BOW);
const SKATERS_POND: [CelebrationFrame; skaters_pond::APPROACH.len() + skaters_pond::GLIDE.len()] =
    opening_then(&skaters_pond::APPROACH, &skaters_pond::GLIDE);

const REGISTRY: [CelebrationSpec; 14] = [
    CelebrationSpec {
        id: CelebrationId::DrumRoll1,
        caption_key: "common.celebration.drum_roll_1",
        frames: &DRUM_ROLL_1,
        areas: &[],
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::DrumRoll2,
        caption_key: "common.celebration.drum_roll_2",
        frames: &DRUM_ROLL_2,
        areas: &[],
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::Trumpets1,
        caption_key: "common.celebration.trumpets_1",
        frames: &TRUMPETS_1,
        areas: &[],
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::Trumpets2,
        caption_key: "common.celebration.trumpets_2",
        frames: &TRUMPETS_2,
        areas: &[],
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::FireworksEve,
        caption_key: "common.celebration.fireworks_eve",
        frames: &FIREWORKS_EVE,
        areas: &fireworks_eve::AREAS,
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::EveOfYule,
        caption_key: "common.celebration.eve_of_yule",
        frames: &EVE_OF_YULE,
        areas: &eve_of_yule::AREAS,
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::SnowmanBow,
        caption_key: "common.celebration.snowman_bow",
        frames: &SNOWMAN_BOW,
        areas: &snowman_bow::AREAS,
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::SkatersPond,
        caption_key: "common.celebration.skaters_pond",
        frames: &SKATERS_POND,
        areas: &skaters_pond::AREAS,
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::MarigoldAvenue,
        caption_key: "common.celebration.marigold_avenue",
        frames: &marigold_avenue::FRAMES,
        areas: &marigold_avenue::AREAS,
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::MakeRoom,
        caption_key: "common.celebration.make_room",
        frames: &make_room::FRAMES,
        areas: &make_room::AREAS,
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::PaperLanterns,
        caption_key: "common.celebration.paper_lanterns",
        frames: &paper_lanterns::FRAMES,
        areas: &paper_lanterns::AREAS,
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::MasksOff,
        caption_key: "common.celebration.masks_off",
        frames: &masks_off::FRAMES,
        areas: &masks_off::AREAS,
        pace: Pace::Steady,
    },
    CelebrationSpec {
        id: CelebrationId::StreetLight,
        caption_key: "common.celebration.street_light",
        frames: &street_light::FRAMES,
        areas: &street_light::AREAS,
        pace: street_light::PACE,
    },
    CelebrationSpec {
        id: CelebrationId::ValleyPost,
        caption_key: "common.celebration.valley_post",
        frames: &valley_post::FRAMES,
        areas: &valley_post::AREAS,
        pace: valley_post::PACE,
    },
];

/// Returns the registry entry for `id`.
pub const fn spec(id: CelebrationId) -> &'static CelebrationSpec {
    &REGISTRY[id.index()]
}
