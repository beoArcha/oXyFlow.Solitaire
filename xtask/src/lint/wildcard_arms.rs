//! Rule `wildcard-arms`: no wildcard arm over a project enum in the TUI.
//!
//! A project enum is an `enum` declared in `crates/*/src`. Production code under
//! `crates/tui/src` outside test code must name every variant where another arm already names
//! one, so the next variant is a compile error instead of a silent default. A payload wildcard
//! (`Variant::Klondike(_)`) is an error when a sibling arm of the same match names a specific
//! payload of that variant, or when the enum is on [`PAYLOAD_EXHAUSTIVE`]; a wildcard over a
//! payload nobody names (`MoveError::NoSuchPile(_)`) stays. Open domains (characters, numbers,
//! external crates' enums) keep their wildcard.

use std::collections::HashSet;
use std::path::{Component, Path};

use syn::spanned::Spanned;
use syn::visit::Visit;

use super::{Finding, Severity, SourceFile};

const RULE: &str = "wildcard-arms";
const TUI_SOURCE: &str = "crates/tui/src";

/// Wildcard arms over a project enum that are intended: file, enclosing function, and the reason.
const ALLOWED: &[(&str, &str, &str)] = &[];

/// Project enums whose payload must always be named when matched directly: enum name and the
/// reason. `Variant` is here because every game sub-rule is a deliberate interface choice.
const PAYLOAD_EXHAUSTIVE: &[(&str, &str)] = &[(
    "Variant",
    "game sub-rules must be chosen explicitly, never by a default",
)];

/// The project enums: every `enum` name declared in the workspace crates, and every variant whose
/// single unnamed field is itself such an enum (`Variant::Klondike(KlondikeVariant)`).
#[derive(Debug, Default)]
pub struct ProjectEnums {
    names: HashSet<String>,
    payloads: HashSet<(String, String)>,
}

/// Every project enum declared in the workspace crates.
pub fn project_enums_from_asts<'a>(
    files: impl IntoIterator<Item = (&'a Path, &'a syn::File)>,
) -> ProjectEnums {
    let crate_sources: Vec<&'a syn::File> = files
        .into_iter()
        .filter(|(path, _)| is_crate_source(path))
        .map(|(_, syntax)| syntax)
        .collect();
    let mut enums = ProjectEnums::default();
    for file in &crate_sources {
        EnumNames {
            names: &mut enums.names,
        }
        .visit_file(file);
    }
    for file in &crate_sources {
        PayloadVariants {
            names: &enums.names,
            payloads: &mut enums.payloads,
        }
        .visit_file(file);
    }
    enums
}

fn is_crate_source(path: &Path) -> bool {
    let mut components = path.components();
    matches!(
        (components.next(), components.next(), components.next()),
        (
            Some(Component::Normal(crates)),
            Some(_),
            Some(Component::Normal(src))
        ) if crates == "crates" && src == "src"
    )
}

#[cfg(test)]
pub fn project_enums(root: &Path) -> Result<ProjectEnums, crate::error::XtaskError> {
    let mut files = Vec::new();
    for crate_dir in super::list_dir(&root.join("crates"))? {
        let src = crate_dir.join("src");
        if !src.is_dir() {
            continue;
        }
        let mut paths = Vec::new();
        super::collect_rust_files(&src, &mut paths)?;
        for path in paths {
            let text =
                std::fs::read_to_string(&path).map_err(|source| crate::error::XtaskError::Io {
                    path: path.clone(),
                    source,
                })?;
            if let Ok(syntax) = syn::parse_file(&text) {
                let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
                files.push((rel, syntax));
            }
        }
    }
    Ok(project_enums_from_asts(
        files.iter().map(|(p, s)| (p.as_path(), s)),
    ))
}

#[cfg(test)]
pub fn check(file: &SourceFile, enums: &ProjectEnums) -> Vec<Finding> {
    check_allowing(file, enums, ALLOWED)
}

#[cfg(test)]
fn check_allowing(
    file: &SourceFile,
    enums: &ProjectEnums,
    allowed: &[(&'static str, &'static str, &'static str)],
) -> Vec<Finding> {
    let Ok(syntax) = syn::parse_file(&file.text) else {
        return Vec::new();
    };
    check_allowing_syntax(file, &syntax, enums, allowed)
}

pub fn check_syntax(file: &SourceFile, syntax: &syn::File, enums: &ProjectEnums) -> Vec<Finding> {
    check_allowing_syntax(file, syntax, enums, ALLOWED)
}

fn check_allowing_syntax(
    file: &SourceFile,
    syntax: &syn::File,
    enums: &ProjectEnums,
    allowed: &[(&'static str, &'static str, &'static str)],
) -> Vec<Finding> {
    if !is_tui_source(&file.path) || super::is_test_path(&file.path) {
        return Vec::new();
    }
    let mut scanner = Scanner {
        file,
        enums,
        allowed,
        functions: Vec::new(),
        impl_types: Vec::new(),
        findings: Vec::new(),
    };
    scanner.visit_file(syntax);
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

struct PayloadVariants<'a> {
    names: &'a HashSet<String>,
    payloads: &'a mut HashSet<(String, String)>,
}

impl<'ast> Visit<'ast> for PayloadVariants<'_> {
    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        for variant in &node.variants {
            let syn::Fields::Unnamed(fields) = &variant.fields else {
                continue;
            };
            let mut fields = fields.unnamed.iter();
            if let (Some(field), None) = (fields.next(), fields.next())
                && holds_project_enum(&field.ty, self.names)
            {
                self.payloads
                    .insert((node.ident.to_string(), variant.ident.to_string()));
            }
        }
    }
}

struct Scanner<'a> {
    file: &'a SourceFile,
    enums: &'a ProjectEnums,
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
        let impl_type = self.impl_types.last().and_then(Option::as_deref);
        let mut payloads = Vec::new();
        for arm in &node.arms {
            direct_payloads(&arm.pat, self.enums, impl_type, &mut payloads);
        }
        let specifics: HashSet<(String, String)> = payloads
            .iter()
            .filter(|payload| !payload.wildcard)
            .map(|payload| (payload.kind.clone(), payload.variant.clone()))
            .collect();
        let allowed = self.is_allowed();
        for payload in &payloads {
            if !payload.wildcard || allowed {
                continue;
            }
            let named = specifics.contains(&(payload.kind.clone(), payload.variant.clone()));
            let exhaustive = PAYLOAD_EXHAUSTIVE
                .iter()
                .any(|(kind, _reason)| payload.kind == *kind);
            if !named && !exhaustive {
                continue;
            }
            self.findings.push(Finding {
                rule: RULE,
                severity: Severity::Error,
                file: self.file.path.clone(),
                line: payload.pat.span().start().line,
                message: format!(
                    "wildcard over the project enum payload of `{}::{}`",
                    payload.kind, payload.variant
                ),
            });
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
            enums: &self.enums.names,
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

fn holds_project_enum(ty: &syn::Type, names: &HashSet<String>) -> bool {
    match ty {
        syn::Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| names.contains(&segment.ident.to_string())),
        _ => false,
    }
}

struct DirectPayload<'a> {
    kind: String,
    variant: String,
    wildcard: bool,
    pat: &'a syn::Pat,
}

fn direct_payloads<'a>(
    pat: &'a syn::Pat,
    project: &ProjectEnums,
    impl_type: Option<&str>,
    out: &mut Vec<DirectPayload<'a>>,
) {
    match pat {
        syn::Pat::Paren(paren) => direct_payloads(&paren.pat, project, impl_type, out),
        syn::Pat::Reference(reference) => {
            direct_payloads(&reference.pat, project, impl_type, out);
        }
        syn::Pat::Or(or) => {
            for case in &or.cases {
                direct_payloads(case, project, impl_type, out);
            }
        }
        syn::Pat::Guard(guard) => direct_payloads(&guard.pat, project, impl_type, out),
        syn::Pat::TupleStruct(tuple_struct) => {
            if tuple_struct.elems.len() != 1 {
                return;
            }
            let Some((kind, variant)) = payload_key(&tuple_struct.path, project, impl_type) else {
                return;
            };
            let Some(payload) = tuple_struct.elems.first() else {
                return;
            };
            let wildcard = matches!(payload, syn::Pat::Wild(_));
            if wildcard || !is_catch_all(payload) {
                out.push(DirectPayload {
                    kind,
                    variant,
                    wildcard,
                    pat,
                });
            }
        }
        _ => {}
    }
}

fn payload_key(
    path: &syn::Path,
    project: &ProjectEnums,
    impl_type: Option<&str>,
) -> Option<(String, String)> {
    let mut segments = path.segments.iter();
    let first = segments.next()?.ident.to_string();
    let second = segments.next()?.ident.to_string();
    if segments.next().is_some() {
        return None;
    }
    let kind = if first == "Self" {
        impl_type?.to_owned()
    } else {
        first
    };
    let name = (kind, second);
    project.payloads.contains(&name).then_some(name)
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

#[cfg(test)]
mod tests;
