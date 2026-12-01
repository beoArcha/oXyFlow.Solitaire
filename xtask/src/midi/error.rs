//! Data-only MIDI error definitions: the error enum and one trivial constructor. Excluded from
//! one Codacy engine in `.codacy.yml` (the `token` field of a syntax error trips its
//! hardcoded-token regex). This file holds only inert data; do not add logic here.

use std::path::{Path, PathBuf};

use thiserror::Error;

/// Error during MIDI score processing or compilation.
#[derive(Debug, Error)]
pub enum MidiError {
    #[error("syntax error in `{path}:{line}` near token `{token}`: {message}")]
    Syntax {
        path: PathBuf,
        line: usize,
        token: String,
        message: String,
    },
    #[error("style directory `{path}` does not exist")]
    MissingStyleDir { path: PathBuf },
    #[error("scores directory `{path}` does not exist")]
    MissingScoresDir { path: PathBuf },
    #[error("scores directory `{path}` is empty")]
    EmptyScoresDir { path: PathBuf },
    #[error("cannot read `{path}`")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot write `{path}`")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl MidiError {
    /// A syntax error in `path` at `line`, quoting the offending score word `token`.
    pub fn syntax(path: &Path, line: usize, token: &str, message: impl Into<String>) -> Self {
        Self::Syntax {
            path: path.to_path_buf(),
            line,
            token: token.to_owned(),
            message: message.into(),
        }
    }
}
