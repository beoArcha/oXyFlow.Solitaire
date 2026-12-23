//! Tests of the exception loading, the text findings plumbing and the path classification of
//! `lint::mod`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;
use crate::error::XtaskError;
use crate::test_support::TempDir;

fn write_bytes(root: &Path, relative: &str, bytes: &[u8]) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directories");
    }
    fs::write(&path, bytes).expect("write the file");
}

fn exceptions_root(content: &str) -> TempDir {
    let dir = TempDir::new("lint-exceptions");
    write_bytes(dir.path(), EXCEPTIONS_FILE, content.as_bytes());
    dir
}

fn exception_table(rule: &str, path: &str, reason: &str) -> String {
    format!("[[exception]]\nrule = \"{rule}\"\npath = \"{path}\"\nreason = \"{reason}\"\n")
}

fn conflict_text() -> Vec<u8> {
    format!(
        "{} HEAD\nours\n{}\ntheirs\n{} feature\n",
        "<".repeat(7),
        "=".repeat(7),
        ">".repeat(7)
    )
    .into_bytes()
}

fn git(dir: &Path, args: &[&str]) {
    let null_device = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", null_device)
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn tracked_repo(name: &str, files: &[(&str, &[u8])]) -> TempDir {
    let dir = TempDir::new(name);
    git(dir.path(), &["init", "-q", "-b", "main"]);
    for (relative, bytes) in files {
        write_bytes(dir.path(), relative, bytes);
    }
    git(dir.path(), &["add", "-A"]);
    dir
}

fn finding(rule: &'static str, file: &str) -> Finding {
    Finding {
        rule,
        severity: Severity::Error,
        file: PathBuf::from(file),
        line: 1,
        message: String::new(),
    }
}

#[test]
fn only_the_two_solver_modules_are_solver_paths() {
    for path in [
        "crates/core/src/solver",
        "crates/core/src/solver/mod.rs",
        "crates/core/src/solver_models",
        "crates/core/src/solver_models/klondike/mod.rs",
    ] {
        assert!(is_solver_path(Path::new(path)), "{path}");
    }
    for path in [
        "crates/core/src/solver_other/mod.rs",
        "crates/core/src/solver_models_extra/mod.rs",
        "crates/tui/src/solver.rs",
    ] {
        assert!(!is_solver_path(Path::new(path)), "{path}");
    }
}

#[test]
fn missing_exceptions_file_gives_no_exceptions_and_no_findings() {
    let root = TempDir::new("lint-exceptions-missing");
    let (exceptions, findings) = load_exceptions(root.path()).expect("load exceptions");
    assert!(exceptions.is_empty());
    assert!(findings.is_empty());
}

#[test]
fn a_valid_exception_is_loaded_without_findings() {
    let root = exceptions_root(&exception_table("loc", "src/big.rs", "data only"));
    let (exceptions, findings) = load_exceptions(root.path()).expect("load exceptions");
    assert_eq!(exceptions.len(), 1);
    assert_eq!(exceptions[0].rule, "loc");
    assert_eq!(exceptions[0].path, "src/big.rs");
    assert_eq!(exceptions[0].function, None);
    assert!(findings.is_empty());
}

#[test]
fn a_function_exception_is_loaded_with_its_function_name() {
    let content = "[[exception]]\nrule = \"ccn\"\npath = \"src/big.rs\"\nfunction = \"heavy\"\nreason = \"kept\"\n";
    let root = exceptions_root(content);
    let (exceptions, findings) = load_exceptions(root.path()).expect("load exceptions");
    assert_eq!(exceptions.len(), 1);
    assert_eq!(exceptions[0].function.as_deref(), Some("heavy"));
    assert!(findings.is_empty());
}

#[test]
fn a_function_exception_silences_only_its_own_ccn_finding() {
    let exceptions = vec![Exception {
        rule: "ccn".to_owned(),
        path: "src/big.rs".to_owned(),
        function: Some("heavy".to_owned()),
    }];
    let mut heavy = finding("ccn", "src/big.rs");
    heavy.message = "function `heavy` has cyclomatic complexity 9 (limit 8)".to_owned();
    assert!(is_excepted(&heavy, &exceptions));
    let mut other = finding("ccn", "src/big.rs");
    other.message = "function `other` has cyclomatic complexity 9 (limit 8)".to_owned();
    assert!(!is_excepted(&other, &exceptions));
    let file = finding("ccn", "src/big.rs");
    assert!(!is_excepted(&file, &exceptions));
}

#[test]
fn an_entry_without_reason_is_an_error_finding_not_an_exception() {
    let root = exceptions_root("[[exception]]\nrule = \"loc\"\npath = \"src/big.rs\"\n");
    let (exceptions, findings) = load_exceptions(root.path()).expect("load exceptions");
    assert!(exceptions.is_empty());
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "exceptions");
    assert_eq!(findings[0].severity, Severity::Error);
    assert_eq!(findings[0].file, PathBuf::from(EXCEPTIONS_FILE));
    assert_eq!(findings[0].line, 1);
    assert_eq!(findings[0].message, "exception #1 has no reason");
}

#[test]
fn an_entry_with_a_blank_reason_is_treated_as_without_reason() {
    let root = exceptions_root(&exception_table("loc", "src/big.rs", "  "));
    let (exceptions, findings) = load_exceptions(root.path()).expect("load exceptions");
    assert!(exceptions.is_empty());
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "exception #1 has no reason");
}

#[test]
fn an_entry_without_rule_needs_a_rule_and_a_path() {
    let root = exceptions_root("[[exception]]\npath = \"src/big.rs\"\nreason = \"data\"\n");
    let (exceptions, findings) = load_exceptions(root.path()).expect("load exceptions");
    assert!(exceptions.is_empty());
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "exception #1 needs a rule and a path");
}

#[test]
fn an_entry_without_path_needs_a_rule_and_a_path() {
    let root = exceptions_root("[[exception]]\nrule = \"loc\"\nreason = \"data\"\n");
    let (exceptions, findings) = load_exceptions(root.path()).expect("load exceptions");
    assert!(exceptions.is_empty());
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "exception #1 needs a rule and a path");
}

#[test]
fn invalid_toml_is_an_exceptions_error() {
    let root = exceptions_root("[[exception]\n");
    assert!(matches!(
        load_exceptions(root.path()),
        Err(XtaskError::Exceptions { .. })
    ));
}

#[test]
fn finding_numbers_count_all_entries_in_order() {
    let content = format!(
        "{}{}",
        exception_table("loc", "src/big.rs", "data only"),
        "[[exception]]\nrule = \"loc\"\npath = \"src/other.rs\"\n"
    );
    let root = exceptions_root(&content);
    let (exceptions, findings) = load_exceptions(root.path()).expect("load exceptions");
    assert_eq!(exceptions.len(), 1);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "exception #2 has no reason");
}

#[test]
fn matching_rule_and_path_is_excepted() {
    let exceptions = vec![Exception {
        rule: "loc".to_owned(),
        path: "src/big.rs".to_owned(),
        function: None,
    }];
    assert!(is_excepted(&finding("loc", "src/big.rs"), &exceptions));
}

#[test]
fn a_different_rule_is_not_excepted() {
    let exceptions = vec![Exception {
        rule: "loc".to_owned(),
        path: "src/big.rs".to_owned(),
        function: None,
    }];
    assert!(!is_excepted(
        &finding("comments", "src/big.rs"),
        &exceptions
    ));
}

#[test]
fn a_different_path_is_not_excepted() {
    let exceptions = vec![Exception {
        rule: "loc".to_owned(),
        path: "src/big.rs".to_owned(),
        function: None,
    }];
    assert!(!is_excepted(&finding("loc", "src/other.rs"), &exceptions));
}

#[test]
fn an_empty_exception_list_excepts_nothing() {
    assert!(!is_excepted(&finding("loc", "src/big.rs"), &[]));
}

#[test]
fn windows_separators_in_the_finding_path_match_a_slash_exception_path() {
    let exceptions = vec![Exception {
        rule: "loc".to_owned(),
        path: "src/big.rs".to_owned(),
        function: None,
    }];
    assert!(is_excepted(&finding("loc", r"src\big.rs"), &exceptions));
}

#[test]
fn a_utf8_file_is_read_as_text_with_its_relative_path() {
    let root = TempDir::new("lint-read-text");
    write_bytes(root.path(), "docs/note.txt", b"hello\n");
    let read = read_text(root.path(), PathBuf::from("docs/note.txt")).expect("read text");
    let read = read.expect("the file is text");
    assert_eq!(read.path, PathBuf::from("docs/note.txt"));
    assert_eq!(read.text, "hello\n");
}

#[test]
fn a_file_with_a_nul_byte_is_skipped() {
    let root = TempDir::new("lint-read-text-nul");
    write_bytes(root.path(), "docs/note.txt", b"hello\0world\n");
    let read = read_text(root.path(), PathBuf::from("docs/note.txt")).expect("read text");
    assert!(read.is_none());
}

#[test]
fn a_non_utf8_file_is_skipped() {
    let root = TempDir::new("lint-read-text-nonutf8");
    write_bytes(root.path(), "docs/note.txt", &[0xFF, 0xFE, b'\n']);
    let read = read_text(root.path(), PathBuf::from("docs/note.txt")).expect("read text");
    assert!(read.is_none());
}

#[test]
fn a_missing_file_is_an_io_error() {
    let root = TempDir::new("lint-read-text-missing");
    assert!(matches!(
        read_text(root.path(), PathBuf::from("docs/absent.txt")),
        Err(XtaskError::Io { .. })
    ));
}

#[test]
fn tests_rs_and_x_tests_rs_file_names_are_test_paths() {
    assert!(is_test_path(Path::new("src/tests.rs")));
    assert!(is_test_path(Path::new("src/foo_tests.rs")));
}

#[test]
fn tests_x_tests_and_test_support_components_are_test_paths() {
    assert!(is_test_path(Path::new("tests/api.rs")));
    assert!(is_test_path(Path::new("src/foo_tests/mod.rs")));
    assert!(is_test_path(Path::new("src/test_support/helper.rs")));
}

#[test]
fn ordinary_source_paths_are_not_test_paths() {
    assert!(!is_test_path(Path::new("src/main.rs")));
    assert!(!is_test_path(Path::new("src/contest.rs")));
    assert!(!is_test_path(Path::new("src/latest/helper.rs")));
}

#[test]
fn a_conflict_marker_in_a_tracked_file_is_reported() {
    let bytes = conflict_text();
    let repo = tracked_repo("lint-text-conflict", &[("note.txt", &bytes)]);
    let findings = text_findings(repo.path()).expect("text findings");
    assert!(
        findings.iter().any(|found| found.rule == "conflict-markers"
            && found.file.as_path() == Path::new("note.txt")),
        "{findings:?}"
    );
}

#[test]
fn an_exception_without_reason_is_reported_by_text_findings() {
    let repo = tracked_repo(
        "lint-text-bad-exception",
        &[(
            EXCEPTIONS_FILE,
            b"[[exception]]\nrule = \"loc\"\npath = \"src/big.rs\"\n",
        )],
    );
    let findings = text_findings(repo.path()).expect("text findings");
    assert!(
        findings.iter().any(|found| {
            found.rule == "exceptions" && found.message == "exception #1 has no reason"
        }),
        "{findings:?}"
    );
}

#[test]
fn an_excepted_conflict_marker_is_not_reported() {
    let bytes = conflict_text();
    let exceptions = exception_table("conflict-markers", "note.txt", "kept on purpose");
    let repo = tracked_repo(
        "lint-text-excepted",
        &[
            ("note.txt", &bytes),
            (EXCEPTIONS_FILE, exceptions.as_bytes()),
        ],
    );
    let findings = text_findings(repo.path()).expect("text findings");
    assert!(
        !findings
            .iter()
            .any(|found| found.rule == "conflict-markers"),
        "{findings:?}"
    );
}

#[test]
fn a_binary_tracked_file_is_skipped_not_reported() {
    let mut bytes = conflict_text();
    bytes.push(0);
    let repo = tracked_repo("lint-text-binary", &[("note.txt", &bytes)]);
    let findings = text_findings(repo.path()).expect("text findings");
    assert!(
        !findings
            .iter()
            .any(|found| found.file.as_path() == Path::new("note.txt")),
        "{findings:?}"
    );
}

#[test]
fn a_function_exception_silences_its_ccn_error_in_a_real_lint_run() {
    let mut source = b"fn heavy() {\n".to_vec();
    for _ in 0..8 {
        source.extend_from_slice(b"    if cond {}\n");
    }
    source.extend_from_slice(b"}\n");
    let exceptions = "[[exception]]\nrule = \"ccn\"\npath = \"crates/core/src/solver/a.rs\"\nfunction = \"heavy\"\nreason = \"test\"\n";
    let repo = tracked_repo(
        "lint-ccn-function-exception",
        &[
            ("crates/core/src/solver/a.rs", &source),
            (EXCEPTIONS_FILE, exceptions.as_bytes()),
        ],
    );
    let result = super::run(repo.path());
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn invalid_exceptions_toml_fails_before_the_text_rules() {
    let bytes = conflict_text();
    let repo = tracked_repo(
        "lint-text-invalid-toml",
        &[("note.txt", &bytes), (EXCEPTIONS_FILE, b"[[exception]\n")],
    );
    assert!(matches!(
        text_findings(repo.path()),
        Err(XtaskError::Exceptions { .. })
    ));
}
