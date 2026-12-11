//! The `Files` line of a task card in `docs/task_list/*.md`.

use std::fs;
use std::path::{Path, PathBuf};

use super::PreflightError;
use super::glob;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub patterns: Vec<String>,
}

impl Card {
    pub fn names(&self, path: &str) -> bool {
        self.patterns
            .iter()
            .any(|pattern| glob::matches(pattern, path))
    }
}

/// The card whose heading is `### <id> —`, from the first task list file that has it.
pub fn find(root: &Path, id: &str) -> Result<Card, PreflightError> {
    for path in task_lists(root)? {
        let text = fs::read_to_string(&path).map_err(|source| PreflightError::Io {
            path: path.clone(),
            source,
        })?;
        if let Some(card) = parse(&text, id) {
            return Ok(card);
        }
    }
    Err(PreflightError::UnknownCard { id: id.to_owned() })
}

fn task_lists(root: &Path) -> Result<Vec<PathBuf>, PreflightError> {
    let dir = root.join("docs").join("task_list");
    let io_error = |source| PreflightError::Io {
        path: dir.clone(),
        source,
    };
    let mut paths = Vec::new();
    for entry in fs::read_dir(&dir).map_err(io_error)? {
        let path = entry.map_err(io_error)?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

pub fn parse(text: &str, id: &str) -> Option<Card> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|line| is_heading(line, id))?;
    let mut patterns = Vec::new();
    let mut in_files = false;
    for line in &lines[start + 1..] {
        let trimmed = line.trim_start();
        if line.starts_with('#') {
            break;
        }
        if trimmed.is_empty() {
            in_files = false;
        } else if is_bullet(trimmed) {
            in_files = match files_value(line) {
                Some(value) => {
                    patterns.extend(backticked(value));
                    true
                }
                None => false,
            };
        } else if in_files {
            patterns.extend(backticked(line));
        }
    }
    Some(Card {
        id: id.to_owned(),
        patterns,
    })
}

/// The markers that open a Markdown list item.
const BULLET_MARKERS: [char; 3] = ['-', '*', '+'];

fn is_bullet(trimmed: &str) -> bool {
    let marker_item = BULLET_MARKERS.iter().any(|&marker| {
        trimmed
            .strip_prefix(marker)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    });
    marker_item || is_numbered_item(trimmed)
}

fn is_numbered_item(trimmed: &str) -> bool {
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    !digits.is_empty() && trimmed[digits.len()..].starts_with(". ")
}

fn is_heading(line: &str, id: &str) -> bool {
    line.strip_prefix("### ")
        .and_then(|rest| rest.strip_prefix(id))
        .is_some_and(|rest| rest.trim_start().starts_with('—'))
}

/// The text after `**Files:**` or `**Shared files:**` on a card bullet such as `- **Files:** ...`.
fn files_value(line: &str) -> Option<&str> {
    let text = line.trim_start().trim_start_matches('-').trim_start();
    text.strip_prefix("**Files:**")
        .or_else(|| text.strip_prefix("**Shared files:**"))
}

fn backticked(value: &str) -> Vec<String> {
    value
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::trim)
        .filter(|span| !span.is_empty())
        .map(str::to_owned)
        .collect()
}
