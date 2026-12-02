//! Formatting and format checking for `.mst` sheets under `assets/audio/`.

use std::fs;
use std::path::Path;

use super::error::{Diagnostic, MstError};
use super::scan::{audio_dir, collect_audio_files, display_rel};

#[derive(Debug, Default)]
pub(super) struct FmtOutcome {
    pub unformatted: Vec<String>,
    pub diagnostics: Vec<Diagnostic>,
}

pub(super) fn fmt_at(root: &Path, check_only: bool) -> Result<FmtOutcome, MstError> {
    let audio_root = audio_dir(root);
    let files = collect_audio_files(&audio_root)?;
    let mut outcome = FmtOutcome::default();

    for path in files.mst {
        let rel = display_rel(root, &path);
        let raw = fs::read_to_string(&path).map_err(|source| MstError::Io {
            path: path.clone(),
            source,
        })?;
        match oxysol_mst::format(&raw) {
            Ok(formatted) if formatted != raw => {
                outcome.unformatted.push(rel);
                if !check_only {
                    fs::write(&path, formatted.as_bytes())
                        .map_err(|source| MstError::Write { path, source })?;
                }
            }
            Ok(_) => {}
            Err(problems) => {
                for problem in problems {
                    outcome.diagnostics.push(Diagnostic::new(
                        rel.clone(),
                        problem.line,
                        problem.column,
                        problem.kind.to_string(),
                    ));
                }
            }
        }
    }

    outcome.diagnostics.sort();
    Ok(outcome)
}
