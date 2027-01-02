//! Validation of borrowed melody themes (`assets/audio/themes/*.abc`) against `.mst` sheets.

mod abc;
mod abc_fields;
mod abc_head;
#[cfg(test)]
mod abc_tests;
mod abc_tokens;
mod credits_scan;
mod match_score;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use oxysol_mst::Sheet;
use serde::Deserialize;

use super::error::{Diagnostic, MstError};
use super::scan::{audio_dir, display_rel};
use abc::{Theme, parse_abc};
use credits_scan::{line_col_at, piece_theme_lines, read_optional_text};
use match_score::{THEME_MATCH_MIN_SCORE, best_match};

pub(super) const CREDITS_REL_PATH: &str = "assets/audio/credits.toml";
const CREDITS_FILE: &str = "credits.toml";
const THEMES_DIR: &str = "themes";
const ABC_EXTENSION: &str = "abc";
const OWN_ORIGIN: &str = "own";

/// Parsed sheet reference needed to verify a piece's theme.
pub(super) struct ThemeSheet {
    pub mst_rel: String,
    pub sheet: Sheet,
}

/// Errors and warnings produced while validating `credits.toml` themes and theme files.
#[derive(Debug, Default)]
pub(super) struct ThemeReport {
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
}

#[derive(Deserialize)]
struct RawCredits {
    #[serde(default)]
    piece: Vec<RawPiece>,
}

#[derive(Deserialize)]
struct RawPiece {
    id: String,
    origin: String,
    theme: Option<String>,
}

/// Checks `credits.toml` `theme` entries, `assets/audio/themes/*.abc` files and melody matches.
pub(super) fn check_themes(
    root: &Path,
    sheets_by_id: &BTreeMap<String, ThemeSheet>,
) -> Result<ThemeReport, MstError> {
    let audio_root = audio_dir(root);
    let themes_dir = audio_root.join(THEMES_DIR);
    let credits_path = audio_root.join(CREDITS_FILE);
    let mut report = ThemeReport::default();

    let credits_text = read_optional_text(&credits_path)?;
    let theme_files = list_theme_files(&themes_dir)?;
    let Some(text) = credits_text else {
        push_orphan_errors(root, &theme_files, &BTreeSet::new(), &mut report.errors);
        return Ok(report);
    };

    let credits: RawCredits = match toml::from_str(&text) {
        Ok(parsed) => parsed,
        Err(err) => {
            let (line, col) = err
                .span()
                .map_or((1, 1), |span| line_col_at(&text, span.start));
            report.errors.push(Diagnostic::new(
                CREDITS_REL_PATH,
                line,
                col,
                format!("invalid TOML: {err}"),
            ));
            return Ok(report);
        }
    };

    let theme_lines = piece_theme_lines(&text);
    let mut referenced = BTreeSet::new();
    let mut cache: BTreeMap<String, Option<Theme>> = BTreeMap::new();

    for piece in &credits.piece {
        let Some(theme_name) = piece.theme.as_deref() else {
            continue;
        };
        let line = theme_lines.get(&piece.id).copied().unwrap_or(1);
        check_piece_theme(
            root,
            &themes_dir,
            piece,
            theme_name,
            line,
            sheets_by_id,
            &mut referenced,
            &mut cache,
            &mut report,
        );
    }

    push_orphan_errors(root, &theme_files, &referenced, &mut report.errors);
    Ok(report)
}

#[allow(
    clippy::too_many_arguments,
    reason = "passes the per-run caches and report without an extra context struct"
)]
fn check_piece_theme(
    root: &Path,
    themes_dir: &Path,
    piece: &RawPiece,
    theme_name: &str,
    line: usize,
    sheets_by_id: &BTreeMap<String, ThemeSheet>,
    referenced: &mut BTreeSet<String>,
    cache: &mut BTreeMap<String, Option<Theme>>,
    report: &mut ThemeReport,
) {
    if piece.origin == OWN_ORIGIN {
        report.errors.push(Diagnostic::new(
            CREDITS_REL_PATH,
            line,
            1,
            format!(
                "piece `{}` has `origin = \"own\"` and cannot have a `theme` (`{theme_name}`)",
                piece.id
            ),
        ));
        return;
    }
    if let Some(reason) = invalid_theme_name_reason(theme_name) {
        report.errors.push(Diagnostic::new(
            CREDITS_REL_PATH,
            line,
            1,
            format!(
                "invalid `theme` `{theme_name}` for piece `{}`: {reason}",
                piece.id
            ),
        ));
        return;
    }
    referenced.insert(theme_name.to_owned());

    let loaded = load_cached_theme(
        root,
        themes_dir,
        piece,
        theme_name,
        line,
        cache,
        &mut report.errors,
    );
    let Some(theme) = loaded else {
        return;
    };
    let Some(entry) = sheets_by_id.get(&piece.id) else {
        return;
    };
    let Some(found) = best_match(&entry.sheet, &theme.notes) else {
        report.warnings.push(Diagnostic::new(
            entry.mst_rel.clone(),
            1,
            1,
            format!(
                "theme `{theme_name}` not found for piece `{}` (no melodic notes to compare)",
                piece.id
            ),
        ));
        return;
    };
    if found.score < THEME_MATCH_MIN_SCORE {
        report.warnings.push(Diagnostic::new(
            entry.mst_rel.clone(),
            1,
            1,
            format!(
                "theme `{theme_name}` not found for piece `{}` (best score {:.2}, limit {THEME_MATCH_MIN_SCORE:.2}, at section `{}`, bar {}, part `{}`)",
                piece.id, found.score, found.section, found.bar, found.part
            ),
        ));
    }
}

fn load_cached_theme<'a>(
    root: &Path,
    themes_dir: &Path,
    piece: &RawPiece,
    theme_name: &str,
    line: usize,
    cache: &'a mut BTreeMap<String, Option<Theme>>,
    errors: &mut Vec<Diagnostic>,
) -> Option<&'a Theme> {
    if !cache.contains_key(theme_name) {
        let path = themes_dir.join(format!("{theme_name}.{ABC_EXTENSION}"));
        let rel = display_rel(root, &path);
        let parsed = match fs::read_to_string(&path) {
            Ok(text) => match parse_abc(&text) {
                Ok(theme) => Some(theme),
                Err(problems) => {
                    for problem in problems {
                        errors.push(Diagnostic::new(
                            rel.clone(),
                            problem.line,
                            problem.column,
                            problem.message,
                        ));
                    }
                    None
                }
            },
            Err(err) => {
                errors.push(Diagnostic::new(
                    CREDITS_REL_PATH,
                    line,
                    1,
                    format!(
                        "cannot read theme file `{rel}` for piece `{}`: {err}",
                        piece.id
                    ),
                ));
                None
            }
        };
        cache.insert(theme_name.to_owned(), parsed);
    }
    cache.get(theme_name).and_then(Option::as_ref)
}

fn invalid_theme_name_reason(name: &str) -> Option<&'static str> {
    if name.trim().is_empty() {
        return Some("must not be empty");
    }
    if name.ends_with(".abc") {
        return Some("omit the `.abc` extension");
    }
    let valid = name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    (!valid).then_some("use lower-case ASCII letters, digits, `_` or `-`")
}

fn list_theme_files(themes_dir: &Path) -> Result<BTreeMap<String, std::path::PathBuf>, MstError> {
    let mut files = BTreeMap::new();
    let entries = match fs::read_dir(themes_dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(files),
        Err(source) => {
            return Err(MstError::Io {
                path: themes_dir.to_path_buf(),
                source,
            });
        }
    };
    for entry in entries {
        let entry = entry.map_err(|source| MstError::Io {
            path: themes_dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.is_file()
            && path.extension().and_then(|e| e.to_str()) == Some(ABC_EXTENSION)
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            files.insert(stem.to_owned(), path);
        }
    }
    Ok(files)
}

fn push_orphan_errors(
    root: &Path,
    theme_files: &BTreeMap<String, std::path::PathBuf>,
    referenced: &BTreeSet<String>,
    errors: &mut Vec<Diagnostic>,
) {
    for (stem, path) in theme_files {
        if !referenced.contains(stem) {
            errors.push(Diagnostic::new(
                display_rel(root, path),
                1,
                1,
                format!("theme file is not named by any piece in `{CREDITS_REL_PATH}`"),
            ));
        }
    }
}
