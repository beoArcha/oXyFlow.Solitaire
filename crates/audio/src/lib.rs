//! Audio library, tag rules, settings API, playlist and real-time mixing engine.

pub mod engine;
pub mod library;
pub mod settings;
pub mod style;

#[cfg(test)]
mod test_support;

pub use engine::{BLOCK_FRAMES, Command, EFFECT_VOICES, Engine};
pub use library::{
    Assets, FileAsset, Library, LibraryError, MAX_SOUNDS, MAX_TAGS, Mix, SoundKey, SoundKind,
    StyleAsset, StyleInfo, Tag,
};
pub use settings::{MAX_LEVEL, Rule, Settings};
pub use style::{Style, StyleError};
