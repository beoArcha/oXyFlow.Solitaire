//! Rule `wildcard-arms`: no wildcard arm over a project enum in the TUI.
//!
//! A project enum is an `enum` declared in `crates/*/src`. Production code under
//! `crates/tui/src` outside test code must name every variant where another arm already names
//! one, so the next variant is a compile error instead of a silent default. Open domains
//! (characters, numbers, external crates' enums) keep their wildcard.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::Visit;

use super::{Finding, Severity, SourceFile};
use crate::error::XtaskError;

const RULE: &str = "wildcard-arms";
const TUI_SOURCE: &str = "crates/tui/src";

/// Wildcard arms over a project enum that are intended: file, enclosing function, and the reason.
const ALLOWED: &[(&str, &str, &str)] = &[];

/// Every `enum` name declared in the workspace crates.
pub fn project_enums(root: &Path) -> Result<HashSet<String>, XtaskError> {
    let mut names = HashSet::new();
    for crate_dir in super::list_dir(&root.join("crates"))? {
        let src = crate_dir.join("src");
        if !src.is_dir() {
            continue;
        }
        let mut paths = Vec::new();
        super::collect_rust_files(&src, &mut paths)?;
        for path in paths {
            let text = std::fs::read_to_string(&path).map_err(|source| XtaskError::Io {
                path: path.clone(),
                source,
            })?;
            let Ok(syntax) = syn::parse_file(&text) else {
                continue;
            };
            let mut collector = EnumNames { names: &mut names };
            collector.visit_file(&syntax);
        }
    }
    Ok(names)
}

pub fn check(file: &SourceFile, enums: &HashSet<String>) -> Vec<Finding> {
    check_allowing(file, enums, ALLOWED)
}

fn check_allowing(
    file: &SourceFile,
    enums: &HashSet<String>,
    allowed: &[(&'static str, &'static str, &'static str)],
) -> Vec<Finding> {
    if !is_tui_source(&file.path) || is_test_path(&file.path) {
        return Vec::new();
    }
    let Ok(syntax) = syn::parse_file(&file.text) else {
        return Vec::new();
    };
    let mut scanner = Scanner {
        file,
        enums,
        allowed,
        functions: Vec::new(),
        impl_types: Vec::new(),
        findings: Vec::new(),
    };
    scanner.visit_file(&syntax);
    scanner.findings
}

struct EnumNames<'a> {
    names: &'a mut HashSet<String>,
}

impl<'ast> Visit<'ast> for EnumNames<'_> {
    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.names.insert(node.ident.to_string());
    }
}

struct Scanner<'a> {
    file: &'a SourceFile,
    enums: &'a HashSet<String>,
    allowed: &'a [(&'static str, &'static str, &'static str)],
    functions: Vec<String>,
    impl_types: Vec<Option<String>>,
    findings: Vec<Finding>,
}

impl<'ast> Visit<'ast> for Scanner<'_> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.function(&node.sig.ident, |scanner| {
            syn::visit::visit_item_fn(scanner, node);
        });
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.function(&node.sig.ident, |scanner| {
            syn::visit::visit_impl_item_fn(scanner, node);
        });
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        self.function(&node.sig.ident, |scanner| {
            syn::visit::visit_trait_item_fn(scanner, node);
        });
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        self.impl_types.push(self_type_name(&node.self_ty));
        syn::visit::visit_item_impl(self, node);
        self.impl_types.pop();
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        if is_test_module(&node.attrs) {
            return;
        }
        syn::visit::visit_item_mod(self, node);
    }

    fn visit_expr_match(&mut self, node: &'ast syn::ExprMatch) {
        if let Some(wildcard) = node.arms.iter().position(|arm| is_catch_all(&arm.pat)) {
            let named = node
                .arms
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != wildcard)
                .find_map(|(_, arm)| self.project_variant(&arm.pat));
            if let Some(name) = named.filter(|_| !self.is_allowed()) {
                let arm = &node.arms[wildcard];
                self.findings.push(Finding {
                    rule: RULE,
                    severity: Severity::Error,
                    file: self.file.path.clone(),
                    line: arm.pat.span().start().line,
                    message: format!("wildcard arm over the project enum `{name}`"),
                });
            }
        }
        syn::visit::visit_expr_match(self, node);
    }
}

impl Scanner<'_> {
    fn function(&mut self, name: &syn::Ident, walk: impl FnOnce(&mut Self)) {
        self.functions.push(name.to_string());
        walk(self);
        self.functions.pop();
    }

    fn project_variant(&self, pat: &syn::Pat) -> Option<String> {
        let impl_type = self.impl_types.last().and_then(Option::as_deref);
        let mut scan = PatternPaths {
            enums: self.enums,
            impl_type,
            found: None,
        };
        scan.visit_pat(pat);
        scan.found
    }

    fn is_allowed(&self) -> bool {
        let path = super::display_path(&self.file.path);
        let function = self
            .functions
            .last()
            .map(String::as_str)
            .unwrap_or_default();
        self.allowed
            .iter()
            .any(|(allowed_path, allowed_function, _reason)| {
                path == *allowed_path && function == *allowed_function
            })
    }
}

struct PatternPaths<'a> {
    enums: &'a HashSet<String>,
    impl_type: Option<&'a str>,
    found: Option<String>,
}

impl<'ast> Visit<'ast> for PatternPaths<'_> {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        if self.found.is_none()
            && let Some(first) = path.segments.first()
        {
            let name = first.ident.to_string();
            let known = if name == "Self" {
                self.impl_type
                    .filter(|kind| self.enums.contains(*kind))
                    .map(str::to_owned)
            } else {
                self.enums.contains(&name).then_some(name)
            };
            self.found = known;
        }
        syn::visit::visit_path(self, path);
    }

    fn visit_pat_guard(&mut self, node: &'ast syn::PatGuard) {
        self.visit_pat(&node.pat);
    }
}

fn is_catch_all(pat: &syn::Pat) -> bool {
    match pat {
        syn::Pat::Wild(_) => true,
        syn::Pat::Ident(ident) => ident.subpat.is_none() && is_binding_name(&ident.ident),
        syn::Pat::Paren(paren) => is_catch_all(&paren.pat),
        syn::Pat::Reference(reference) => is_catch_all(&reference.pat),
        syn::Pat::Or(or) => or.cases.iter().any(is_catch_all),
        _ => false,
    }
}

/// syn parses a lone identifier such as `None` or a constant as a binding too; Rust bindings are
/// lower-case, so only those are the catch-all a default arm is written with.
fn is_binding_name(ident: &syn::Ident) -> bool {
    ident
        .to_string()
        .chars()
        .next()
        .is_some_and(|first| first == '_' || first.is_lowercase())
}

fn self_type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(path) => path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string()),
        _ => None,
    }
}

fn is_test_module(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .parse_args::<syn::Meta>()
                .is_ok_and(|meta| meta.path().is_ident("test"))
    })
}

fn is_tui_source(path: &Path) -> bool {
    path.starts_with(Path::new(TUI_SOURCE))
}

fn is_test_path(path: &Path) -> bool {
    let name = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
    if name == "tests.rs" || name.ends_with("_tests.rs") {
        return true;
    }
    path.components().any(|component| {
        let name = component.as_os_str().to_str().unwrap_or_default();
        name.ends_with("_tests") || name == "tests" || name == "test_support"
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn enums(names: &[&str]) -> HashSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    fn source(path: &str, text: &str) -> SourceFile {
        SourceFile {
            path: PathBuf::from(path),
            text: text.to_owned(),
        }
    }

    const SAMPLE: &str = "crates/tui/src/widgets/sample.rs";

    #[test]
    fn wildcard_over_a_project_enum_is_flagged() {
        let code = r#"
            fn pick(action: Action) -> u8 {
                match action {
                    Action::Up => 1,
                    _ => 2,
                }
            }
        "#;
        let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "wildcard-arms");
        assert_eq!(findings[0].severity, Severity::Error);
        assert_eq!(findings[0].line, 5);
        assert!(findings[0].message.contains("Action"));
    }

    #[test]
    fn binding_catch_all_over_a_project_enum_is_flagged() {
        let code = r#"
            fn pick(action: Action) -> u8 {
                match action {
                    Action::Up => 1,
                    other => 2,
                }
            }
        "#;
        let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].line, 5);
    }

    #[test]
    fn nested_variants_and_self_are_flagged() {
        let code = r#"
            fn pick(action: Option<Action>) -> u8 {
                match action {
                    Some(Action::Up) => 1,
                    None => 2,
                    _ => 3,
                }
            }

            impl Screen {
                fn row(self) -> u8 {
                    match self {
                        Self::Board => 1,
                        _ => 2,
                    }
                }
            }
        "#;
        let findings = check(&source(SAMPLE, code), &enums(&["Action", "Screen"]));
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].line, 6);
        assert_eq!(findings[1].line, 14);
    }

    #[test]
    fn wildcard_over_an_open_domain_passes() {
        let code = r#"
            fn pick(key: KeyCode, c: char) -> u8 {
                let first = match key {
                    KeyCode::Enter => 1,
                    _ => 2,
                };
                match c {
                    'a' => 1,
                    _ => first,
                }
            }
        "#;
        let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
        assert!(findings.is_empty());
    }

    #[test]
    fn guarded_wildcards_are_not_defaults() {
        let code = r#"
            fn pick(action: Action, blocked: bool) -> u8 {
                match action {
                    Action::Up => 1,
                    _ if blocked => 2,
                    Action::Down => 3,
                }
            }
        "#;
        let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
        assert!(findings.is_empty());
    }

    #[test]
    fn test_modules_are_ignored() {
        let code = r#"
            #[cfg(test)]
            mod tests {
                fn pick(action: Action) -> u8 {
                    match action {
                        Action::Up => 1,
                        _ => 2,
                    }
                }
            }
        "#;
        let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
        assert!(findings.is_empty());
    }

    #[test]
    fn test_files_and_other_crates_are_ignored() {
        let code = r#"
            fn pick(action: Action) -> u8 {
                match action {
                    Action::Up => 1,
                    _ => 2,
                }
            }
        "#;
        let allowed = enums(&["Action"]);
        assert!(
            check(
                &source("crates/tui/src/widgets/sample_tests.rs", code),
                &allowed
            )
            .is_empty()
        );
        assert!(
            check(
                &source("crates/tui/src/widgets/tests/sample.rs", code),
                &allowed
            )
            .is_empty()
        );
        assert!(check(&source("crates/core/src/sample.rs", code), &allowed).is_empty());
    }

    #[test]
    fn an_allowed_site_passes() {
        let code = r#"
            fn pick(action: Action) -> u8 {
                match action {
                    Action::Up => 1,
                    _ => 2,
                }
            }
        "#;
        let table = [(SAMPLE, "pick", "the default is the point of this match")];
        let findings = check_allowing(&source(SAMPLE, code), &enums(&["Action"]), &table);
        assert!(findings.is_empty());
    }

    #[test]
    fn project_enums_names_the_workspace_types() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask lives in the workspace");
        let names = project_enums(root).expect("the crates are readable");
        for name in [
            "Action",
            "Screen",
            "Modal",
            "Variant",
            "GameFamily",
            "Token",
        ] {
            assert!(names.contains(name), "missing `{name}`");
        }
        assert!(!names.contains("KeyCode"));
    }
}
