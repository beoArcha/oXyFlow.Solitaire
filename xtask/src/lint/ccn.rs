//! Rule `ccn`: cyclomatic complexity per function and per file.

use syn::visit::Visit;

use super::{Finding, Severity, SourceFile};

/// Function complexity above this is an error in the solver and a warning elsewhere (T-101).
const FUNCTION_LIMIT: usize = 8;
/// File complexity (the sum over its functions) above this is an error in the solver.
const FILE_LIMIT: usize = 30;
const BASE_COMPLEXITY: usize = 1;

/// Checks one parsed file. Test files and code under `#[cfg(test)]` are skipped.
pub fn check_syntax(file: &SourceFile, syntax: &syn::File) -> Vec<Finding> {
    if super::is_test_path(&file.path) {
        return Vec::new();
    }
    let solver = super::is_solver_path(&file.path);
    let severity = if solver {
        Severity::Error
    } else {
        Severity::Warning
    };
    let mut collector = FunctionCollector::default();
    collector.visit_file(syntax);
    let mut findings = Vec::new();
    let mut total = 0;
    for function in &collector.functions {
        let ccn = measure_ccn(function.block);
        total += ccn;
        if ccn > FUNCTION_LIMIT {
            findings.push(Finding {
                rule: "ccn",
                severity,
                file: file.path.clone(),
                line: function.line,
                message: format!(
                    "function `{}` has cyclomatic complexity {ccn} (limit {FUNCTION_LIMIT})",
                    function.name
                ),
            });
        }
    }
    if total > FILE_LIMIT {
        findings.push(Finding {
            rule: "ccn",
            severity,
            file: file.path.clone(),
            line: 1,
            message: format!("file has cyclomatic complexity {total} (limit {FILE_LIMIT})"),
        });
    }
    findings
}

fn measure_ccn(block: &syn::Block) -> usize {
    let mut visitor = CcnVisitor {
        complexity: BASE_COMPLEXITY,
    };
    visitor.visit_block(block);
    visitor.complexity
}

struct FunctionToLint<'a> {
    name: String,
    line: usize,
    block: &'a syn::Block,
}

#[derive(Default)]
struct FunctionCollector<'a> {
    functions: Vec<FunctionToLint<'a>>,
}

impl<'a> Visit<'a> for FunctionCollector<'a> {
    fn visit_item(&mut self, node: &'a syn::Item) {
        if item_has_cfg_test(node) {
            return;
        }
        syn::visit::visit_item(self, node);
    }

    fn visit_item_fn(&mut self, node: &'a syn::ItemFn) {
        let line = node.sig.ident.span().start().line;
        self.functions.push(FunctionToLint {
            name: node.sig.ident.to_string(),
            line,
            block: &node.block,
        });
        syn::visit::visit_item_fn(self, node);
    }

    fn visit_impl_item(&mut self, node: &'a syn::ImplItem) {
        if impl_item_has_cfg_test(node) {
            return;
        }
        syn::visit::visit_impl_item(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'a syn::ImplItemFn) {
        let line = node.sig.ident.span().start().line;
        self.functions.push(FunctionToLint {
            name: node.sig.ident.to_string(),
            line,
            block: &node.block,
        });
        syn::visit::visit_impl_item_fn(self, node);
    }

    fn visit_trait_item(&mut self, node: &'a syn::TraitItem) {
        if trait_item_has_cfg_test(node) {
            return;
        }
        syn::visit::visit_trait_item(self, node);
    }

    fn visit_trait_item_fn(&mut self, node: &'a syn::TraitItemFn) {
        if let Some(block) = &node.default {
            let line = node.sig.ident.span().start().line;
            self.functions.push(FunctionToLint {
                name: node.sig.ident.to_string(),
                line,
                block,
            });
        }
        syn::visit::visit_trait_item_fn(self, node);
    }
}

struct CcnVisitor {
    complexity: usize,
}

impl CcnVisitor {
    fn add(&mut self) {
        self.complexity += 1;
    }
}

impl<'ast> Visit<'ast> for CcnVisitor {
    fn visit_stmt(&mut self, stmt: &'ast syn::Stmt) {
        if matches!(stmt, syn::Stmt::Item(_)) {
            return;
        }
        syn::visit::visit_stmt(self, stmt);
    }

    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.add();
        syn::visit::visit_expr_if(self, node);
    }

    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.add();
        syn::visit::visit_expr_while(self, node);
    }

    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.add();
        syn::visit::visit_expr_for_loop(self, node);
    }

    fn visit_expr_loop(&mut self, node: &'ast syn::ExprLoop) {
        self.add();
        syn::visit::visit_expr_loop(self, node);
    }

    fn visit_expr_match(&mut self, node: &'ast syn::ExprMatch) {
        self.complexity += node.arms.len();
        syn::visit::visit_expr_match(self, node);
    }

    fn visit_expr_binary(&mut self, node: &'ast syn::ExprBinary) {
        if matches!(node.op, syn::BinOp::And(_) | syn::BinOp::Or(_)) {
            self.add();
        }
        syn::visit::visit_expr_binary(self, node);
    }

    fn visit_expr_try(&mut self, node: &'ast syn::ExprTry) {
        self.add();
        syn::visit::visit_expr_try(self, node);
    }
}

fn has_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| match &attr.meta {
        syn::Meta::List(list) if list.path.is_ident("cfg") => {
            list.tokens.to_string().trim() == "test"
        }
        _ => false,
    })
}

fn item_has_cfg_test(item: &syn::Item) -> bool {
    match item {
        syn::Item::Const(node) => has_cfg_test(&node.attrs),
        syn::Item::Enum(node) => has_cfg_test(&node.attrs),
        syn::Item::Fn(node) => has_cfg_test(&node.attrs),
        syn::Item::Impl(node) => has_cfg_test(&node.attrs),
        syn::Item::Macro(node) => has_cfg_test(&node.attrs),
        syn::Item::Mod(node) => has_cfg_test(&node.attrs),
        syn::Item::Static(node) => has_cfg_test(&node.attrs),
        syn::Item::Struct(node) => has_cfg_test(&node.attrs),
        syn::Item::Trait(node) => has_cfg_test(&node.attrs),
        syn::Item::TraitAlias(node) => has_cfg_test(&node.attrs),
        syn::Item::Type(node) => has_cfg_test(&node.attrs),
        syn::Item::Union(node) => has_cfg_test(&node.attrs),
        syn::Item::Use(node) => has_cfg_test(&node.attrs),
        _ => false,
    }
}

fn impl_item_has_cfg_test(item: &syn::ImplItem) -> bool {
    let attrs = match item {
        syn::ImplItem::Const(node) => &node.attrs,
        syn::ImplItem::Fn(node) => &node.attrs,
        syn::ImplItem::Macro(node) => &node.attrs,
        syn::ImplItem::Type(node) => &node.attrs,
        _ => return false,
    };
    has_cfg_test(attrs)
}

fn trait_item_has_cfg_test(item: &syn::TraitItem) -> bool {
    let attrs = match item {
        syn::TraitItem::Const(node) => &node.attrs,
        syn::TraitItem::Fn(node) => &node.attrs,
        syn::TraitItem::Macro(node) => &node.attrs,
        syn::TraitItem::Type(node) => &node.attrs,
        _ => return false,
    };
    has_cfg_test(attrs)
}

#[cfg(test)]
#[path = "ccn/tests.rs"]
mod tests;
