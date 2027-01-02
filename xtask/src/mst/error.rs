//! Error and diagnostic types for `.mst` sheet tooling.

use std::fmt;
use std::io;
use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diagnostic {
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl Diagnostic {
    pub fn new(
        path: impl Into<String>,
        line: usize,
        column: usize,
        message: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            line,
            column,
            message: message.into(),
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: {}",
            self.path, self.line, self.column, self.message
        )
    }
}

#[derive(Debug, Error)]
pub enum MstError {
    #[error("cannot read `{path}`")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write `{path}`")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("`mst` check failed with {count} problem(s)")]
    Failed { count: usize },
    #[error("{count} `.mst` file(s) need formatting; run `cargo xtask mst fmt`")]
    Unformatted { count: usize },
    #[error("unknown sound style `{id}` (available: {})", available.join(", "))]
    UnknownStyle { id: String, available: Vec<String> },
    #[error("no sound styles found under `{path}`")]
    NoStyles { path: PathBuf },
    #[error("cannot parse sound style `{path}`")]
    Style {
        path: PathBuf,
        #[source]
        source: oxysol_audio::StyleError,
    },
    #[error("cannot load MIDI sequence for `{path}`")]
    Sequence {
        path: PathBuf,
        #[source]
        source: oxysol_music::SequenceError,
    },
    #[error("cannot start synthesizer for `{path}`")]
    Synth {
        path: PathBuf,
        #[source]
        source: oxysol_music::SynthError,
    },
    #[error("cannot parse audio manifest `{path}`")]
    Manifest {
        path: PathBuf,
        #[source]
        source: Box<toml::de::Error>,
    },
    #[error("unknown piece `{id}` (available: {})", available.join(", "))]
    UnknownPiece { id: String, available: Vec<String> },
    #[error("piece `{id}` has no timeline because it has no time signature or sections")]
    NoTimeline { id: String },
    #[error("cannot serialize timeline for `{id}`")]
    TimelineJson {
        id: String,
        #[source]
        source: serde_json::Error,
    },
}
