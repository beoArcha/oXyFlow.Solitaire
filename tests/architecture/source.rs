//! Source reading (each file once per run) and the generic forbidden-name check.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::rules::SourceRule;

fn cache() -> &'static Mutex<HashMap<PathBuf, String>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, String>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The text of one source file, read once per run.
pub fn source_text(path: &Path) -> String {
    let mut cache = cache()
        .lock()
        .expect("the source cache lock must not be poisoned");
    if let Some(found) = cache.get(path) {
        return found.clone();
    }
    let message = format!("failed to read {}", path.display());
    let text = std::fs::read_to_string(path).expect(&message);
    cache.insert(path.to_path_buf(), text.clone());
    text
}

pub fn rule_files(rule: &SourceRule) -> Vec<PathBuf> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join(rule.path);
    if base.extension().is_some_and(|ext| ext == "rs") {
        return vec![base];
    }
    let mut files = Vec::new();
    collect_rs_files(&base, &mut files);
    assert!(
        !files.is_empty(),
        "expected to find .rs files in {}",
        base.display()
    );
    files
}

/// The original 1-based line of the first match of `pattern` in a compact
/// view, via its per-character line map, or 0.
pub fn compact_pattern_line(compact: &str, lines: &[usize], pattern: &str) -> usize {
    compact
        .find(pattern)
        .map_or(0, |at| lines[compact[..at].chars().count()])
}

/// The 1-based line of the first line containing `pattern`, or 0.
pub fn pattern_line(text: &str, pattern: &str) -> usize {
    text.lines()
        .position(|line| line.contains(pattern))
        .map_or(0, |index| index + 1)
}

/// Every forbidden name of one source row must be absent from the code of its
/// files (comments, strings and test code do not count as code).
pub fn check_source(rule: &SourceRule) {
    for file in rule_files(rule) {
        if crate::code_view::is_test_file(&file) {
            continue;
        }
        let view = crate::code_view::code_view(&source_text(&file));
        for pattern in rule.forbidden {
            let line = pattern_line(&view, pattern);
            assert!(
                line == 0,
                "{}:{line}: forbidden pattern `{pattern}` (rule for {})",
                file.display(),
                rule.path
            );
        }
        let (compact, compact_lines) = crate::code_view::compact_code_view_lines(&view);
        for pattern in rule.forbidden {
            let line = compact_pattern_line(&compact, &compact_lines, pattern);
            assert!(
                line == 0,
                "{}:{line}: forbidden pattern `{pattern}` (rule for {}, spaced form)",
                file.display(),
                rule.path
            );
        }
        let grouped = crate::code_view::std_group_members(&compact);
        for member in rule.grouped_forbidden {
            let line = compact_pattern_line(&compact, &compact_lines, "std::{");
            assert!(
                !grouped.iter().any(|found| found == member),
                "{}:{line}: forbidden grouped import member `std::{{...,{member},...}}` (rule for {})",
                file.display(),
                rule.path
            );
        }
    }
}
