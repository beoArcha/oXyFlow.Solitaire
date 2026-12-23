use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;
use crate::test_support::TempDir;

fn source_at(path: &str, text: &str) -> SourceFile {
    SourceFile {
        path: PathBuf::from(path),
        text: text.to_owned(),
    }
}

fn parsed_sources(files: &[(&str, &str)]) -> Vec<(SourceFile, Option<syn::File>)> {
    files
        .iter()
        .map(|(path, text)| {
            let file = source_at(path, text);
            let syntax = syn::parse_file(text).ok();
            (file, syntax)
        })
        .collect()
}

fn raw_sources(files: &[(&str, &str)]) -> Vec<(SourceFile, Option<syn::File>)> {
    files
        .iter()
        .map(|(path, text)| (source_at(path, text), None))
        .collect()
}

fn file_metrics<'a>(metrics: &'a Metrics, path: &str) -> &'a FileMetrics {
    metrics
        .files
        .iter()
        .find(|file| file.path.as_path() == Path::new(path))
        .unwrap()
}

fn repeated_lines(prefix: &str, count: usize) -> String {
    let mut text = String::new();
    for _ in 0..count {
        text.push_str(prefix);
        text.push('\n');
    }
    text
}

#[test]
fn a_window_repeated_across_modules_is_counted() {
    let code = repeated_lines("let a = b + c;", 6);
    let metrics = measure(&raw_sources(&[
        ("crates/core/src/solver_models/klondike/a.rs", &code),
        ("crates/core/src/solver_models/yukon/b.rs", &code),
    ]));
    let first = file_metrics(&metrics, "crates/core/src/solver_models/klondike/a.rs");
    assert_eq!(first.duplicated, first.token_count);
    assert_eq!(metrics.modules.len(), 1);
    assert_eq!(
        metrics.modules[0].duplicated,
        metrics.modules[0].token_count
    );
}

#[test]
fn a_window_repeated_inside_one_module_is_not_counted() {
    let code = repeated_lines("let a = b + c;", 6);
    let metrics = measure(&raw_sources(&[
        ("crates/core/src/solver_models/klondike/a.rs", &code),
        ("crates/core/src/solver_models/klondike/b.rs", &code),
    ]));
    for path in [
        "crates/core/src/solver_models/klondike/a.rs",
        "crates/core/src/solver_models/klondike/b.rs",
    ] {
        let file = file_metrics(&metrics, path);
        assert_eq!(file.duplicated, 0, "{path}");
    }
    assert_eq!(metrics.modules[0].duplicated, 0);
}

#[test]
fn a_window_repeated_within_one_file_is_not_counted() {
    let code = repeated_lines("let a = b + c;", 6);
    let metrics = measure(&raw_sources(&[(
        "crates/core/src/solver_models/klondike/a.rs",
        &code,
    )]));
    let file = file_metrics(&metrics, "crates/core/src/solver_models/klondike/a.rs");
    assert_eq!(file.duplicated, 0);
}

#[test]
fn string_contents_and_comments_are_not_production_tokens() {
    let mut first = "fn f() {\n".to_owned();
    let mut second = "fn f() {\n".to_owned();
    for index in 0..4 {
        first.push_str(&format!(
            "    let s = \"one{index}\"; // note\n    let t = 'a';\n"
        ));
        second.push_str(&format!(
            "    let s = \"two{index}\"; /* note */\n    let t = 'b';\n"
        ));
    }
    first.push_str("}\n");
    second.push_str("}\n");
    let metrics = measure(&parsed_sources(&[
        ("crates/core/src/solver_models/klondike/a.rs", &first),
        ("crates/core/src/solver_models/yukon/b.rs", &second),
    ]));
    let file = file_metrics(&metrics, "crates/core/src/solver_models/klondike/a.rs");
    assert!(file.token_count > WINDOW_TOKENS);
    assert_eq!(file.duplicated, file.token_count);
}

#[test]
fn code_under_cfg_test_is_not_a_production_token() {
    let production: String = (0..4).map(|_| "    let a = 1;\n").collect();
    let with_test = format!(
        "fn f() {{\n{production}}}\n#[cfg(test)]\nfn helper() {{\n    let b = 2;\n    let c = 3;\n}}\n"
    );
    let without_test = format!("fn f() {{\n{production}}}\n");
    let metrics = measure(&parsed_sources(&[
        ("crates/core/src/solver_models/klondike/a.rs", &with_test),
        ("crates/core/src/solver_models/yukon/b.rs", &without_test),
    ]));
    let first = file_metrics(&metrics, "crates/core/src/solver_models/klondike/a.rs");
    let second = file_metrics(&metrics, "crates/core/src/solver_models/yukon/b.rs");
    assert_eq!(first.token_count, second.token_count);
    assert_eq!(first.duplicated, first.token_count);
}

#[test]
fn a_file_under_one_hundred_production_lines_is_exempt() {
    let small = repeated_lines("let a = 0;", 99);
    let files = raw_sources(&[
        ("crates/core/src/solver_models/klondike/a.rs", &small),
        ("crates/core/src/solver_models/yukon/b.rs", &small),
    ]);
    let metrics = measure(&files);
    assert!(file_metrics(&metrics, "crates/core/src/solver_models/klondike/a.rs").is_small());
    let findings = check_syntax(&files);
    assert!(
        findings
            .iter()
            .any(|finding| finding.message.starts_with("module duplication"))
    );
    assert!(!findings.iter().any(|finding| {
        finding
            .file
            .ends_with("crates/core/src/solver_models/klondike/a.rs")
    }));
    assert!(!findings.iter().any(|finding| {
        finding
            .file
            .ends_with("crates/core/src/solver_models/yukon/b.rs")
    }));
}

#[test]
fn a_file_at_one_hundred_production_lines_is_not_small_and_is_reported() {
    let large = repeated_lines("let a = 0;", 100);
    let files = raw_sources(&[
        ("crates/core/src/solver_models/klondike/a.rs", &large),
        ("crates/core/src/solver_models/yukon/b.rs", &large),
    ]);
    let metrics = measure(&files);
    assert!(!file_metrics(&metrics, "crates/core/src/solver_models/klondike/a.rs").is_small());
    let findings = check_syntax(&files);
    assert!(findings.iter().any(|finding| {
        finding.rule == "duplication"
            && finding.severity == Severity::Error
            && finding
                .file
                .ends_with("crates/core/src/solver_models/klondike/a.rs")
            && finding.message.starts_with("file duplication")
    }));
}

#[test]
fn a_configuration_file_is_exempt_from_the_file_limit() {
    let table = repeated_lines("const C: u8 = 1;", 110);
    let files = parsed_sources(&[
        ("crates/core/src/solver_models/klondike/table.rs", &table),
        ("crates/core/src/solver_models/yukon/table.rs", &table),
    ]);
    let metrics = measure(&files);
    let file = file_metrics(&metrics, "crates/core/src/solver_models/klondike/table.rs");
    assert!(file.is_config);
    assert!(!file.is_small());
    let findings = check_syntax(&files);
    assert!(
        findings
            .iter()
            .any(|finding| finding.message.starts_with("module duplication"))
    );
    assert!(
        !findings
            .iter()
            .any(|finding| finding.message.starts_with("file duplication"))
    );
}

#[test]
fn module_declarations_and_reexports_are_configuration() {
    let declarations = "mod a;\nmod b;\npub use a::X;\n";
    let syntax = syn::parse_str::<syn::File>(declarations).unwrap();
    assert!(is_configuration(Some(&syntax)));

    let constants = "const A: u8 = 1;\npub static B: [u8; 2] = [0, 1];\ntype C = u8;\n";
    let syntax = syn::parse_str::<syn::File>(constants).unwrap();
    assert!(is_configuration(Some(&syntax)));

    let logic = "const A: u8 = 1;\nfn f() {}\n";
    let syntax = syn::parse_str::<syn::File>(logic).unwrap();
    assert!(!is_configuration(Some(&syntax)));

    let inline_mod = "mod tests {}\n";
    let syntax = syn::parse_str::<syn::File>(inline_mod).unwrap();
    assert!(!is_configuration(Some(&syntax)));
}

#[test]
fn the_solver_module_limit_is_an_error_and_elsewhere_a_warning() {
    let shared = repeated_lines("let a = b + c;", 6);
    for module in ["crates/core/src/solver", "crates/core/src/solver_models"] {
        let first = format!("{module}/klondike/a.rs");
        let second = format!("{module}/yukon/b.rs");
        let solver_files = raw_sources(&[(&first, &shared), (&second, &shared)]);
        let solver_findings = check_syntax(&solver_files);
        assert!(
            solver_findings.iter().any(|finding| {
                finding.severity == Severity::Error && finding.file.as_path() == Path::new(module)
            }),
            "{module}"
        );
    }

    let other_files = raw_sources(&[
        ("crates/tui/src/screens/board/a.rs", &shared),
        ("crates/tui/src/screens/stats/b.rs", &shared),
    ]);
    let other_findings = check_syntax(&other_files);
    assert!(!other_findings.is_empty());
    assert!(
        other_findings
            .iter()
            .all(|finding| finding.severity == Severity::Warning)
    );
}

#[test]
fn test_files_are_skipped() {
    let shared = repeated_lines("let a = b + c;", 110);
    let files = raw_sources(&[
        ("crates/core/src/solver_models/klondike/a.rs", &shared),
        ("crates/core/src/solver_models/yukon/tests.rs", &shared),
    ]);
    let metrics = measure(&files);
    assert_eq!(metrics.files.len(), 1);
    assert_eq!(
        metrics.files[0].path,
        PathBuf::from("crates/core/src/solver_models/klondike/a.rs")
    );
    assert_eq!(metrics.files[0].duplicated, 0);
}

#[test]
fn a_reasoned_exception_silences_one_file_in_a_real_lint_run() {
    let root = TempDir::new("lint-duplication-exception");
    let repo = root.path();
    let git = |args: &[&str]| {
        let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
        let output = Command::new("git")
            .args(args)
            .current_dir(repo)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", null)
            .output()
            .expect("git starts");
        assert!(output.status.success());
    };
    git(&["init", "-q", "-b", "main"]);
    let write = |path: &str, text: &str| {
        let target = repo.join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(&target, text).expect("write file");
    };
    let duplicate: String = (0..120).map(|_| "let a = 0;\n").collect();
    let tail = repeated_lines("let unique_a = 1;", 60);
    write(
        "crates/core/src/solver_models/klondike/a.rs",
        &format!("{duplicate}{tail}"),
    );
    write(
        "crates/core/src/solver_models/yukon/b.rs",
        &repeated_lines("let a = 0;", 90),
    );
    for index in 0..3 {
        let mut unique = String::new();
        for line in 0..200 {
            unique.push_str(&format!("let u{index}_{line} = {line};\n"));
        }
        write(
            &format!("crates/core/src/solver_models/spider/u{index}.rs"),
            &unique,
        );
    }
    write(
        "lint-exceptions.toml",
        "[[exception]]\nrule = \"duplication\"\npath = \"crates/core/src/solver_models/klondike/a.rs\"\nreason = \"test\"\n",
    );
    git(&["add", "-A"]);
    let result = crate::lint::run(repo);
    assert!(result.is_ok(), "{result:?}");
}
