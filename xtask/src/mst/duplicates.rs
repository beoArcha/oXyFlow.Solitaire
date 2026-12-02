//! Cross-sheet rule: two sheets must not share the same `description`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::error::{Diagnostic, MstError};
use super::scan::display_rel;

const DUPLICATE_LINE: usize = 1;
const DUPLICATE_COLUMN: usize = 1;

pub(super) fn duplicate_description_diagnostics(
    root: &Path,
    mst_paths: &[PathBuf],
) -> Result<Vec<Diagnostic>, MstError> {
    let mut by_description: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in mst_paths {
        let raw = fs::read_to_string(path).map_err(|source| MstError::Io {
            path: path.clone(),
            source,
        })?;
        let Ok(sheet) = oxysol_mst::parse(&raw) else {
            continue;
        };
        if let Some(description) = sheet.description {
            by_description
                .entry(description)
                .or_default()
                .push(display_rel(root, path));
        }
    }

    let mut diagnostics = Vec::new();
    for paths in by_description.values().filter(|paths| paths.len() > 1) {
        for path in paths {
            let others: Vec<&str> = paths
                .iter()
                .filter(|other| *other != path)
                .map(String::as_str)
                .collect();
            diagnostics.push(Diagnostic::new(
                path.clone(),
                DUPLICATE_LINE,
                DUPLICATE_COLUMN,
                format!("description is the same as `{}`", others.join("`, `")),
            ));
        }
    }
    Ok(diagnostics)
}
