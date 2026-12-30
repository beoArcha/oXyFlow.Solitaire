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
#[cfg(feature = "device")]
pub use player::{Loader, Player, PlayerError};
pub use settings::{MAX_LEVEL, Rule, Settings};
pub use style::{Style, StyleError};
