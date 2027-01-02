//! Line-number and optional-file helpers used when reporting `credits.toml` theme diagnostics.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::super::error::MstError;

pub(super) fn piece_theme_lines(text: &str) -> BTreeMap<String, usize> {
    let mut lines = BTreeMap::new();
    let mut current_id: Option<String> = None;
    for (idx, raw) in text.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed == "[[piece]]" {
            current_id = None;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("id")
            && let Some(value) = parse_quoted_assignment(rest)
        {
            current_id = Some(value);
        } else if let Some(rest) = trimmed.strip_prefix("theme")
            && parse_quoted_assignment(rest).is_some()
            && let Some(id) = &current_id
        {
            lines.insert(id.clone(), idx + 1);
        }
    }
    lines
}

fn parse_quoted_assignment(rest: &str) -> Option<String> {
    let value = rest.trim_start().strip_prefix('=')?.trim();
    value
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .or_else(|| {
            value
                .strip_prefix('\'')
                .and_then(|inner| inner.strip_suffix('\''))
        })
        .map(str::to_owned)
}

pub(super) fn read_optional_text(path: &Path) -> Result<Option<String>, MstError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(MstError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

pub(super) fn line_col_at(text: &str, offset: usize) -> (usize, usize) {
    let prefix = text.get(..offset).unwrap_or("");
    let line = prefix.matches('\n').count() + 1;
    let last_nl = prefix.rfind('\n').map_or(0, |pos| pos + 1);
    let col = prefix[last_nl..].chars().count() + 1;
    (line, col)
}
