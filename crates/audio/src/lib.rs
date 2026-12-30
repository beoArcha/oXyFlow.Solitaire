//! Audio library, tag rules, settings API, playlist and real-time mixing engine.

pub mod clip;
pub mod engine;
pub mod library;
#[cfg(feature = "device")]
pub mod player;
pub mod settings;
pub mod style;

#[cfg(test)]
mod test_support;

pub use clip::Clip;
pub use engine::{
    Audition, Command, EFFECT_VOICES, Engine, Listen, ListenPlan, MAX_CLIPS, PlaylistState,
    SeekAudition,
};
pub use library::{
    Assets, FileAsset, Library, LibraryError, MAX_SOUNDS, MAX_TAGS, Mix, SoundKey, StyleAsset,
    StyleInfo, Tag,
};
pub use oxysol_music::{
    DEFAULT_SPEED_PERCENT, MAX_SPEED_PERCENT, MIN_SPEED_PERCENT, SPEED_STEP_PERCENT,
    clamp_speed_percent,
};
#[cfg(feature = "device")]
pub use player::{Loader, Player, PlayerError};
pub use settings::{
    EQ_BANDS, EQ_FLAT, EQ_FREQUENCIES_HZ, EQ_MAX_DB, EQ_MIN_DB, MAX_LEVEL, Rule, Settings,
    clamp_equalizer,
};
pub use style::{Style, StyleError};
