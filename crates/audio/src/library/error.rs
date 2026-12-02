//! Error types for loading an audio [`super::Library`].

use thiserror::Error;

use crate::style::StyleError;
use oxysol_music::SequenceError;

/// Failure to load audio assets into a [`super::Library`].
#[derive(Debug, Error)]
pub enum LibraryError {
    #[error("sample rate must be positive")]
    ZeroSampleRate,
    #[error("no sound styles provided")]
    NoStyles,
    #[error("sound style has an empty id")]
    EmptyStyleId,
    #[error("duplicate sound style `{style}`")]
    DuplicateStyle { style: String },
    #[error("sound style `{style}` has invalid style.toml")]
    StyleParse {
        style: String,
        #[source]
        source: StyleError,
    },
    #[error("audio manifest is not valid TOML")]
    ManifestParse(#[from] toml::de::Error),
    #[error("audio manifest is missing `version`")]
    MissingVersion,
    #[error("unsupported audio manifest version {version}")]
    UnsupportedVersion { version: i64 },
    #[error("sound library has {count} entries (max {max})")]
    TooManySounds { count: usize, max: usize },
    #[error("sound library has {count} tags (max {max})")]
    TooManyTags { count: usize, max: usize },
    #[error("manifest sound #{index} has an empty id")]
    EmptySoundId { index: usize },
    #[error("manifest sound `{id}` has unknown kind `{kind}`")]
    UnknownKind { id: String, kind: String },
    #[error("manifest sound `{id}` of kind `{kind}` must not declare style `{style}`")]
    UnexpectedStyle {
        id: String,
        kind: String,
        style: String,
    },
    #[error("manifest effect `{id}` is missing a style")]
    MissingEffectStyle { id: String },
    #[error("manifest effect `{id}` references unknown style `{style}`")]
    UnknownEffectStyle { id: String, style: String },
    #[error("duplicate sound `{id}`")]
    DuplicateSound { id: String },
    #[error("duplicate effect `{id}` for style `{style}`")]
    DuplicateEffect { id: String, style: String },
    #[error("sound `{id}` is declared with conflicting kinds")]
    ConflictingKind { id: String },
    #[error("sound `{id}` has an empty tag")]
    EmptyTag { id: String },
    #[error("sound `{id}` has invalid file path `{file}`")]
    InvalidFile { id: String, file: String },
    #[error("sound `{id}` references missing file `{file}`")]
    MissingFile { id: String, file: String },
    #[error("sound `{id}` file `{file}` is not a Standard MIDI File")]
    Midi {
        id: String,
        file: String,
        #[source]
        source: SequenceError,
    },
}
