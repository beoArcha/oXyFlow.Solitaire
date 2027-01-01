use std::path::PathBuf;

use super::*;

fn findings(code: &str) -> Vec<Finding> {
    let file = SourceFile {
        path: PathBuf::from("sample.rs"),
        text: code.to_owned(),
    };
    check(&file)
}

fn assert_clean(code: &str) {
    assert_eq!(findings(code), Vec::new(), "unexpected finding in:\n{code}");
}

#[test]
fn line_comment_inside_function_body_is_error() {
    let found = findings("fn f() {\n    // note\n    let x = 1;\n}\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].rule, "comments");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(found[0].line, 2);
    assert!(found[0].message.contains("function body"));
}

#[test]
fn block_comment_inside_function_body_is_error() {
    let found = findings("fn f() {\n    /* note */\n    let x = 1;\n}\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
}

#[test]
fn comment_inside_method_and_trait_default_body_is_error() {
    let method = "struct S;\nimpl S {\n    fn m(&self) {\n        // note\n    }\n}\n";
    let found = findings(method);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 4);

    let default_body = "trait T {\n    fn m(&self) {\n        // note\n    }\n}\n";
    assert_eq!(findings(default_body).len(), 1);
}

#[test]
fn comment_outside_any_function_is_allowed() {
    assert_clean("// top level note\nfn f() {}\n// after the function\n");
    assert_clean("/* block note */\nconst X: u8 = 1;\n");
    assert_clean("trait T {\n    fn required(&self); // outside any body\n}\n");
}

#[test]
fn double_slash_inside_normal_string_is_not_a_comment() {
    assert_clean("fn f() -> &'static str {\n    \"// not a comment\"\n}\n");
}

#[test]
fn double_slash_inside_raw_string_is_not_a_comment() {
    assert_clean("fn f() -> &'static str {\n    r#\"// not /* a comment */\"#\n}\n");
}

#[test]
fn doc_comment_on_item_nested_in_body_is_allowed() {
    assert_clean("fn outer() {\n    /// documented\n    fn inner() {}\n    inner();\n}\n");
    assert_clean("fn outer() {\n    //! inner documentation\n    let _ = 1;\n}\n");
}

#[test]
fn safety_comment_before_unsafe_is_allowed() {
    assert_clean(
        "fn read(p: *const u8) -> u8 {\n    // SAFETY: the caller guarantees p is valid.\n    unsafe { *p }\n}\n",
    );
}

#[test]
fn comment_that_only_looks_like_safety_is_error() {
    let found =
        findings("fn read(p: *const u8) -> u8 {\n    // Safe: fine\n    unsafe { *p }\n}\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
}

#[test]
fn decorative_separators_are_error_everywhere() {
    let code = "// ------\nfn a() {}\n// =====\n/*****/\nfn b() {\n    // ----\n}\n";
    let found = findings(code);
    let lines: Vec<usize> = found.iter().map(|finding| finding.line).collect();
    assert_eq!(lines, vec![1, 3, 4, 6]);
    assert!(
        found
            .iter()
            .all(|finding| finding.severity == Severity::Error)
    );
    assert!(found[0].message.contains("separator"));
    assert!(found[3].message.contains("separator"));
}

#[test]
fn short_and_mixed_comments_are_not_separators() {
    assert!(!is_separator("//"));
    assert!(!is_separator("////"));
    assert!(!is_separator("/**/"));
    assert!(!is_separator("// --"));
    assert!(!is_separator("// ok"));
    assert!(!is_separator("// ---- section ----"));
    assert!(is_separator("// ------"));
    assert!(is_separator("/*****/"));
    assert!(is_separator("/* ====== */"));
}

#[test]
fn file_that_does_not_parse_still_reports_separators() {
    let found = findings("fn broken( {\n// ----\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
}

#[test]
fn card_and_decision_ids_are_errors_in_every_comment_kind() {
    let code = concat!(
        "//! Module note for O-204 and BF-01.\n",
        "/// Doc note (T-70, P8-31).\n",
        "// Line note for M-02 and D-06.\n",
        "/* Block note for R-18 and P10-01 and U-03. */\n",
        "fn f() {}\n",
    );
    let found = findings(code);
    let summary: Vec<(usize, &str)> = found
        .iter()
        .map(|finding| (finding.line, finding.message.as_str()))
        .collect();
    assert_eq!(found.len(), 9, "{summary:?}");
    for (needle, line) in [
        ("O-204", 1),
        ("BF-01", 1),
        ("T-70", 2),
        ("P8-31", 2),
        ("M-02", 3),
        ("D-06", 3),
        ("R-18", 4),
        ("P10-01", 4),
        ("U-03", 4),
    ] {
        assert!(
            found.iter().any(|f| f.line == line
                && f.severity == Severity::Error
                && f.message.contains(needle)),
            "missing {needle} on line {line}: {summary:?}"
        );
    }
}

#[test]
fn move_codes_keys_midi_notes_fonts_and_standards_are_not_ids() {
    assert_clean(concat!(
        "//! Move codes: T2-T5, T2-T5x3, T3-F1, T3.1-F1, W-P4.2, P4.2-W, P1.1..P4.10.\n",
        "//! Keys: F1, F11, F12, Alt+Enter, Ctrl+Cmd+F, Ctrl-Z.\n",
        "//! Audio and math: C-1, C1, C4, C7, A4, channel-10, draw-1, draw-3, k-1, t-1, c-1.\n",
        "//! Fonts and standards: oXySol Mono, UTF-8, UTF-16, ANSI-16, ANSI-256, SHA-256, SHA-512, FNV-1a, ISO-8859-1, WGL4, ASCII.\n",
        "//! Suffixed tokens: R-01x, T-70a, O-204_extra.\n",
        "//! Globs: crates/*/src, locales/*/rules.toml.\n",
        "fn f() -> &'static str {\n",
        "    \"decision T-49 in a string is ignored\"\n",
        "}\n",
    ));
}

#[test]
fn ids_inside_safety_comments_are_still_errors() {
    let found = findings(
        "fn read(p: *const u8) -> u8 {\n    // SAFETY: T-70 caller guarantees validity.\n    unsafe { *p }\n}\n",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
    assert!(found[0].message.contains("T-70"));
}
