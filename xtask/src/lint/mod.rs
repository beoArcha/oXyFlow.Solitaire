//! Source lint runner. Rule modules return findings; this module collects the sources, applies
//! `lint-exceptions.toml` and prints the result.

pub mod ccn;
pub mod comments;
pub mod conflict_markers;
pub mod decision_ids;
pub mod duplication;
pub mod err_arms;
pub mod err_types;
pub mod loc;
pub mod nesting;
pub mod wildcard_arms;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::XtaskError;

const EXCEPTIONS_FILE: &str = "lint-exceptions.toml";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    pub file: PathBuf,
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub path: PathBuf,
    pub text: String,
}

struct Exception {
    rule: String,
    path: String,
    function: Option<String>,
}

pub fn run(root: &Path) -> Result<(), XtaskError> {
    let (exceptions, mut findings) = load_exceptions(root)?;
    let sources: Vec<(SourceFile, Option<syn::File>)> = collect_sources(root)?
        .into_iter()
        .map(|file| {
            let syntax = syn::parse_file(&file.text).ok();
            (file, syntax)
        })
        .collect();
    let enums = wildcard_arms::project_enums_from_asts(
        sources
            .iter()
            .filter_map(|(file, syntax)| syntax.as_ref().map(|ast| (file.path.as_path(), ast))),
    );
    for (file, syntax) in &sources {
        findings.extend(loc::check(file));
        if let Some(ast) = syntax {
            findings.extend(nesting::check_syntax(file, ast));
            findings.extend(ccn::check_syntax(file, ast));
        }
        findings.extend(comments::check_syntax(file, syntax.as_ref()));
        if let Some(ast) = syntax {
            findings.extend(err_arms::check_syntax(file, ast));
            findings.extend(err_types::check_syntax(file, ast));
            findings.extend(wildcard_arms::check_syntax(file, ast, &enums));
        }
    }
    findings.extend(duplication::check_syntax(&sources));
    findings.extend(text_rule_findings(root)?);
    findings.retain(|finding| !is_excepted(finding, &exceptions));
    for finding in &findings {
        print_finding(finding);
    }
    let errors = findings
        .iter()
        .filter(|finding| finding.severity == Severity::Error)
        .count();
    if errors == 0 {
        Ok(())
    } else {
        Err(XtaskError::LintFailed { count: errors })
    }
}

/// The text rules (conflict markers, decision IDs) with `lint-exceptions.toml` applied, as `preflight` runs them.
pub fn text_findings(root: &Path) -> Result<Vec<Finding>, XtaskError> {
    let (exceptions, mut findings) = load_exceptions(root)?;
    findings.extend(text_rule_findings(root)?);
    findings.retain(|finding| !is_excepted(finding, &exceptions));
    Ok(findings)
}

fn text_rule_findings(root: &Path) -> Result<Vec<Finding>, XtaskError> {
    let texts = collect_tracked_texts(root)?;
    let mut findings: Vec<Finding> = texts.iter().flat_map(conflict_markers::check).collect();
    findings.extend(decision_ids::check(&texts));
    Ok(findings)
}

pub fn print_finding(finding: &Finding) {
    let level = match finding.severity {
        Severity::Warning => "WARNING",
        Severity::Error => "ERROR",
    };
    println!(
        "{level} {} {}:{} {}",
        finding.rule,
        display_path(&finding.file),
        finding.line,
        finding.message
    );
}

fn load_exceptions(root: &Path) -> Result<(Vec<Exception>, Vec<Finding>), XtaskError> {
    let path = root.join(EXCEPTIONS_FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            return Ok((Vec::new(), Vec::new()));
        }
        Err(source) => return Err(XtaskError::Io { path, source }),
    };
    let table: toml::Table = text.parse().map_err(|source| XtaskError::Exceptions {
        path: path.clone(),
        source,
    })?;
    let entries = table
        .get("exception")
        .and_then(toml::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut exceptions = Vec::new();
    let mut findings = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let fields = entry.as_table();
        let field = |key: &str| {
            fields
                .and_then(|table| table.get(key))
                .and_then(toml::Value::as_str)
                .map(str::to_owned)
        };
        let reason = field("reason").filter(|reason| !reason.trim().is_empty());
        match (field("rule"), field("path"), reason) {
            (Some(rule), Some(path), Some(_)) => exceptions.push(Exception {
                rule,
                path,
                function: field("function").filter(|name| !name.trim().is_empty()),
            }),
            (Some(_), Some(_), None) => {
                findings.push(exception_finding(index, "has no reason"));
            }
            _ => findings.push(exception_finding(index, "needs a rule and a path")),
        }
    }
    Ok((exceptions, findings))
}

fn exception_finding(index: usize, problem: &str) -> Finding {
    Finding {
        rule: "exceptions",
        severity: Severity::Error,
        file: PathBuf::from(EXCEPTIONS_FILE),
        line: 1,
        message: format!("exception #{} {problem}", index + 1),
    }
}

fn is_excepted(finding: &Finding, exceptions: &[Exception]) -> bool {
    let path = display_path(&finding.file);
    exceptions.iter().any(|exception| {
        if exception.rule != finding.rule || exception.path != path {
            return false;
        }
        match &exception.function {
            None => true,
            Some(function) => {
                finding.rule == "ccn"
                    && finding
                        .message
                        .starts_with(&format!("function `{function}` "))
            }
        }
    })
}

/// The modules of the solver: its public functions, and the models and searches behind them.
const SOLVER_MODULES: [&str; 2] = ["crates/core/src/solver", "crates/core/src/solver_models"];

/// Whether `path` is in a solver module, where the complexity and duplication limits are errors.
pub(crate) fn is_solver_path(path: &Path) -> bool {
    SOLVER_MODULES.iter().any(|module| path.starts_with(module))
}

fn collect_sources(root: &Path) -> Result<Vec<SourceFile>, XtaskError> {
    let mut paths = Vec::new();
    for dir in source_roots(root)? {
        collect_rust_files(&dir, &mut paths)?;
    }
    paths.sort();
    paths.iter().map(|path| read_source(root, path)).collect()
}

fn collect_tracked_texts(root: &Path) -> Result<Vec<SourceFile>, XtaskError> {
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .map_err(|source| XtaskError::Spawn {
            program: "git".to_owned(),
            source,
        })?;
    if !output.status.success() {
        return Err(XtaskError::StepFailed {
            step: "lint",
            code: output.status.code(),
        });
    }
    let mut files = Vec::new();
    for name in output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
    {
        let relative = PathBuf::from(String::from_utf8_lossy(name).into_owned());
        if let Some(file) = read_text(root, relative)? {
            files.push(file);
        }
    }
    Ok(files)
}

/// Reads a tracked file as text. Binary files (a NUL byte or invalid UTF-8, such as the fonts) are
/// skipped, not reported: they are not text and cannot hold a conflict marker line.
fn read_text(root: &Path, relative: PathBuf) -> Result<Option<SourceFile>, XtaskError> {
    let path = root.join(&relative);
    let bytes = fs::read(&path).map_err(|source| XtaskError::Io {
        path: path.clone(),
        source,
    })?;
    if bytes.contains(&0) {
        return Ok(None);
    }
    match String::from_utf8(bytes) {
        Ok(text) => Ok(Some(SourceFile {
            path: relative,
            text,
        })),
        Err(_) => Ok(None),
    }
}

fn source_roots(root: &Path) -> Result<Vec<PathBuf>, XtaskError> {
    let mut roots = vec![
        root.join("src"),
        root.join("tests"),
        root.join("xtask").join("src"),
    ];
    for parent in ["crates", "dev"] {
        let dir = root.join(parent);
        if !dir.is_dir() {
            continue;
        }
        for crate_dir in list_dir(&dir)? {
            roots.push(crate_dir.join("src"));
            roots.push(crate_dir.join("tests"));
        }
    }
    Ok(roots.into_iter().filter(|dir| dir.is_dir()).collect())
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), XtaskError> {
    for path in list_dir(dir)? {
        if path.is_dir() {
            collect_rust_files(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

fn list_dir(dir: &Path) -> Result<Vec<PathBuf>, XtaskError> {
    let io_error = |source: io::Error| XtaskError::Io {
        path: dir.to_path_buf(),
        source,
    };
    fs::read_dir(dir)
        .map_err(io_error)?
        .map(|entry| entry.map(|entry| entry.path()).map_err(io_error))
        .collect()
}

fn read_source(root: &Path, path: &Path) -> Result<SourceFile, XtaskError> {
    let text = fs::read_to_string(path).map_err(|source| XtaskError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let relative = path.strip_prefix(root).unwrap_or(path).to_path_buf();
    Ok(SourceFile {
        path: relative,
        text,
    })
}

/// Whether `path` is test code by its name: `tests.rs`, `*_tests.rs`, or a file under a `tests`,
/// `*_tests` or `test_support` folder.
pub(crate) fn is_test_path(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or_default();
    if name == "tests.rs" || name.ends_with("_tests.rs") {
        return true;
    }
    path.components().any(|component| {
        let name = component.as_os_str().to_str().unwrap_or_default();
        name.ends_with("_tests") || name == "tests" || name == "test_support"
    })
}

fn display_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests;
