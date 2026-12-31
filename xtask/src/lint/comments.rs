//! Rule `comments`: no ordinary comment inside a function or method body, no decorative
//! separator anywhere, and no card or decision ID in any comment (including doc comments and
//! tests). Doc comments and `// SAFETY:` comments are allowed inside bodies.

mod task_ids;

use std::ops::Range;

use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};
use syn::visit::Visit;

use super::{Finding, Severity, SourceFile};

const SAFETY_PREFIX: &str = "// SAFETY:";
const SEPARATOR_MIN_LEN: usize = 3;

#[cfg(test)]
pub fn check(file: &SourceFile) -> Vec<Finding> {
    let syntax = syn::parse_str::<syn::File>(&file.text).ok();
    check_syntax(file, syntax.as_ref())
}

pub fn check_syntax(file: &SourceFile, syntax: Option<&syn::File>) -> Vec<Finding> {
    let bodies = syntax.map(function_bodies).unwrap_or_default();
    collect_comments(&file.text)
        .iter()
        .flat_map(|comment| findings_for(file, comment, &bodies))
        .collect()
}

struct Comment<'a> {
    start: usize,
    text: &'a str,
    doc: bool,
}

fn findings_for(file: &SourceFile, comment: &Comment<'_>, bodies: &[Range<usize>]) -> Vec<Finding> {
    let mut found = Vec::new();
    let line = line_of(&file.text, comment.start);
    let make = |message: String| Finding {
        rule: "comments",
        severity: Severity::Error,
        file: file.path.clone(),
        line,
        message,
    };
    if is_separator(comment.text) {
        found.push(make(
            "decorative separator comment; remove it or name the section in code".to_owned(),
        ));
    } else if is_inside_body(comment.start, bodies) && !is_allowed_in_body(comment) {
        found.push(make(
            "comment inside a function body; use a well-named function or constant instead"
                .to_owned(),
        ));
    }
    for id in task_ids::find_ids(comment.text) {
        found.push(make(format!(
            "card or decision ID `{id}` in comment; explain the reason in words instead"
        )));
    }
    found
}

fn is_inside_body(start: usize, bodies: &[Range<usize>]) -> bool {
    bodies.iter().any(|body| body.contains(&start))
}

fn is_allowed_in_body(comment: &Comment<'_>) -> bool {
    comment.doc || comment.text.starts_with(SAFETY_PREFIX)
}

fn collect_comments(text: &str) -> Vec<Comment<'_>> {
    let mut comments = Vec::new();
    let mut start = 0;
    for token in tokenize(text, FrontmatterAllowed::No) {
        let end = start + token.len as usize;
        if let (Some(doc), Some(lexeme)) = (doc_flag(token.kind), text.get(start..end)) {
            comments.push(Comment {
                start,
                text: lexeme,
                doc,
            });
        }
        start = end;
    }
    comments
}

fn doc_flag(kind: TokenKind) -> Option<bool> {
    match kind {
        TokenKind::LineComment { doc_style } | TokenKind::BlockComment { doc_style, .. } => {
            Some(doc_style.is_some())
        }
        _ => None,
    }
}

fn is_separator(lexeme: &str) -> bool {
    let symbols: Vec<char> = separator_body(lexeme)
        .chars()
        .filter(|symbol| !symbol.is_whitespace())
        .collect();
    match symbols.split_first() {
        Some((first, rest)) => {
            symbols.len() >= SEPARATOR_MIN_LEN
                && first.is_ascii_punctuation()
                && rest.iter().all(|symbol| symbol == first)
        }
        None => false,
    }
}

fn separator_body(lexeme: &str) -> &str {
    match lexeme.strip_prefix("/*") {
        Some(inner) => inner.strip_suffix("*/").unwrap_or(inner),
        None => lexeme.strip_prefix("//").unwrap_or(lexeme),
    }
}

fn function_bodies(file: &syn::File) -> Vec<Range<usize>> {
    let mut collector = BodyCollector::default();
    collector.visit_file(file);
    collector.bodies
}

#[derive(Default)]
struct BodyCollector {
    bodies: Vec<Range<usize>>,
}

impl BodyCollector {
    fn add(&mut self, block: &syn::Block) {
        let open = block.brace_token.span.open().byte_range();
        let close = block.brace_token.span.close().byte_range();
        self.bodies.push(open.start..close.end);
    }
}

impl<'ast> Visit<'ast> for BodyCollector {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.add(&node.block);
        syn::visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.add(&node.block);
        syn::visit::visit_impl_item_fn(self, node);
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        if let Some(block) = &node.default {
            self.add(block);
        }
        syn::visit::visit_trait_item_fn(self, node);
    }
}

fn line_of(text: &str, offset: usize) -> usize {
    text.get(..offset)
        .map_or(1, |before| before.matches('\n').count() + 1)
}

#[cfg(test)]
#[path = "comments/tests.rs"]
mod tests;
