//! The error type of `scenarios`.

use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ScenariosError {
    #[error("cannot read `{path}`")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot start `{program}`")]
    Spawn {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("cannot read output from `{program}`")]
    ReadOutput {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("cannot wait for `{program}`")]
    Wait {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("building `oxysol` with `--features dev-bridge` failed (exit code {code:?})")]
    BuildFailed { code: Option<i32> },
    #[error("cargo output did not report the `oxysol` binary path")]
    ExecutableNotFound,
    #[error("no `.jsonl` scenarios found in `{dir}`")]
    NoScenarios { dir: PathBuf },
    #[error("unknown scenario `{name}`; known scenarios: {known}")]
    UnknownScenario { name: String, known: String },
    #[error("invalid scenario line in `{path}`")]
    Scenario {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("no scenario could run at the requested viewports")]
    NoSupportedViewport,
    #[error("invalid viewport `{value}`; expected <cols>x<rows> with non-zero sizes")]
    InvalidViewport { value: String },
    #[error("invalid manifest `{path}`")]
    Manifest {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("{count} scenario run(s) failed")]
    Failed { count: usize },
}
