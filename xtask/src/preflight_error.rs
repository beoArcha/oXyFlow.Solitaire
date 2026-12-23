//! The error type of `preflight`.

use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum PreflightError {
    #[error("cannot start `git`")]
    Spawn(#[source] io::Error),
    #[error("`git {command}` failed (exit code {code:?}): {stderr}")]
    Git {
        command: String,
        code: Option<i32>,
        stderr: String,
    },
    #[error("`git {command}` printed text that is not UTF-8")]
    NotUtf8 { command: String },
    #[error("`git {command}` did not print two commit counts")]
    Counts { command: String },
    #[error("no card `{id}` in `docs/task_list/*.md`")]
    UnknownCard { id: String },
    #[error("cannot read `{path}`")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}
