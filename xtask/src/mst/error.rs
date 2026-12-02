//! Error and diagnostic types for `.mst` sheet tooling.

use std::fmt;
use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// A single problem reported against an `.mst`, `.mid`, or manifest file.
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

/// Errors returned by `cargo xtask mst` commands.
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
}
