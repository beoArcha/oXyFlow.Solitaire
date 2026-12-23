use std::path::PathBuf;

use super::*;

fn source_at(path: &str, code: &str) -> SourceFile {
    SourceFile {
        path: PathBuf::from(path),
        text: code.to_owned(),
    }
}

fn check_source(path: &str, code: &str) -> Vec<Finding> {
    let file = source_at(path, code);
    let syntax: syn::File = syn::parse_str(code).unwrap();
    check_syntax(&file, &syntax)
}

fn ccn(code: &str) -> usize {
    let syntax: syn::File = syn::parse_str(code).unwrap();
    let mut collector = FunctionCollector::default();
    collector.visit_file(&syntax);
    let first = collector.functions.first().unwrap();
    measure_ccn(first.block)
}

fn function_with_ccn(name: &str, target: usize) -> String {
    let mut code = format!("fn {name}() {{\n");
    for _ in 1..target {
        code.push_str("    if cond {}\n");
    }
    code.push_str("}\n");
    code
}

#[test]
fn a_plain_function_has_complexity_one() {
    let code = "fn sample() { let x = 1; }";
    assert_eq!(ccn(code), 1);
}

#[test]
fn each_counted_construct_adds_one() {
    assert_eq!(ccn("fn f() { if a {} }"), 2);
    assert_eq!(ccn("fn f() { if a {} else if b {} }"), 3);
    assert_eq!(ccn("fn f() { while a {} }"), 2);
    assert_eq!(ccn("fn f() { for x in xs {} }"), 2);
    assert_eq!(ccn("fn f() { loop { break; } }"), 2);
    assert_eq!(ccn("fn f() { match x { 0 => {}, _ => {} } }"), 3);
    assert_eq!(ccn("fn f() { let _ = a && b; }"), 2);
    assert_eq!(ccn("fn f() { let _ = a || b; }"), 2);
    assert_eq!(ccn("fn f() { let _ = work()?; }"), 2);
}

#[test]
fn combined_constructs_add_up() {
    let code = r#"
        fn f() {
            if a {}
            while b {}
            for x in xs {}
            loop { break; }
            match x { 0 => {}, _ => {} }
            let _ = a && b;
            let _ = a || b;
            let _ = work()?;
        }
    "#;
    assert_eq!(ccn(code), 10);
}

#[test]
fn a_closure_counts_towards_its_enclosing_function() {
    let code = r#"
        fn sample() {
            let f = |x| if x && y { 1 } else { 2 };
            f(3);
        }
    "#;
    assert_eq!(ccn(code), 3);

    let syntax: syn::File = syn::parse_str(code).unwrap();
    let mut collector = FunctionCollector::default();
    collector.visit_file(&syntax);
    assert_eq!(collector.functions.len(), 1);
}

#[test]
fn code_under_cfg_test_is_skipped() {
    let code = r#"
        fn small() {}
        #[cfg(test)]
        fn huge() {
            if a {} if b {} if c {} if d {} if e {} if f {} if g {} if h {} if i {}
        }
        #[cfg(test)]
        mod tests {
            fn also_huge() {
                if a {} if b {} if c {} if d {} if e {} if f {} if g {} if h {} if i {}
            }
        }
        struct S;
        impl S {
            #[cfg(test)]
            fn helper(&self) {
                if a {} if b {} if c {} if d {} if e {} if f {} if g {} if h {} if i {}
            }
        }
    "#;
    assert!(check_source("crates/core/src/solver_models/klondike/mod.rs", code).is_empty());
}

#[test]
fn test_files_are_skipped() {
    let code = function_with_ccn("wide", 12);
    for path in [
        "src/tests.rs",
        "src/board_tests.rs",
        "crates/core/src/solver_models/tests/api.rs",
        "crates/core/src/test_support/helper.rs",
    ] {
        assert!(check_source(path, &code).is_empty(), "{path}");
    }
}

#[test]
fn solver_complexity_findings_are_errors() {
    let code = function_with_ccn("wide", FUNCTION_LIMIT + 1);
    for path in [
        "crates/core/src/solver/mod.rs",
        "crates/core/src/solver_models/klondike/mod.rs",
    ] {
        let findings = check_source(path, &code);
        assert_eq!(findings.len(), 1, "{path}");
        assert_eq!(findings[0].rule, "ccn");
        assert_eq!(findings[0].severity, Severity::Error, "{path}");
        assert_eq!(findings[0].line, 1);
        assert!(findings[0].message.contains("wide"));
        assert!(findings[0].message.contains("9"));
        assert!(findings[0].message.contains("limit 8"));
    }
}

#[test]
fn complexity_findings_outside_the_solver_are_warnings() {
    let code = function_with_ccn("wide", FUNCTION_LIMIT + 1);
    let findings = check_source("crates/core/src/games/mod.rs", &code);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Warning);
}

#[test]
fn file_complexity_sums_the_functions() {
    let mut code = String::new();
    for index in 0..4 {
        code.push_str(&function_with_ccn(&format!("part_{index}"), 8));
    }
    let findings = check_source("crates/core/src/solver_models/klondike/mod.rs", &code);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "ccn");
    assert_eq!(findings[0].severity, Severity::Error);
    assert_eq!(findings[0].line, 1);
    assert!(findings[0].message.contains("32"));
    assert!(findings[0].message.contains("limit 30"));

    let outside = check_source("crates/core/src/games/mod.rs", &code);
    assert_eq!(outside.len(), 1);
    assert_eq!(outside[0].severity, Severity::Warning);
}

#[test]
fn a_file_at_the_limits_has_no_findings() {
    let mut code = String::new();
    for index in 0..3 {
        code.push_str(&function_with_ccn(&format!("part_{index}"), 8));
    }
    assert!(check_source("crates/core/src/solver_models/klondike/mod.rs", &code).is_empty());
}
