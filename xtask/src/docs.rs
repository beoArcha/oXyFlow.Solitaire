//! The `docs` command: delegates to `build/check-docs.js`, shared with the
//! documentation-only pull request path in CI so both run the exact same checks.

use std::path::Path;
use std::process::Command;

use crate::error::XtaskError;

const SCRIPT: &str = "build/check-docs.js";

pub fn run(root: &Path) -> Result<(), XtaskError> {
    let status = Command::new("node")
        .arg(SCRIPT)
        .current_dir(root)
        .status()
        .map_err(|source| XtaskError::Spawn {
            program: "node".to_owned(),
            source,
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(XtaskError::StepFailed {
            step: "docs",
            code: status.code(),
        })
    }
}
