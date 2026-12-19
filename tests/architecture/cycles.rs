//! `crate::` path extraction and the module graph (T-97): a module is its
//! path, so `screens.rs`, `screens/mod.rs` and inline `mod screens` agree.

use std::collections::BTreeSet;
use std::path::Path;

/// One production source file: its module path segments and its raw text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceUnit {
    pub module: Vec<String>,
    pub text: String,
}

/// An edge between full module paths, as segment lists.
pub type ModuleEdge = (Vec<String>, Vec<String>);

/// The module path of the file at `rel` below a crate source root:
/// `screens.rs`, `screens/mod.rs` and inline `mod screens` are `["screens"]`.
pub fn file_module(rel: &Path) -> Vec<String> {
    let mut segments: Vec<String> = rel
        .parent()
        .map(|parent| {
            parent
                .components()
                .filter_map(|part| part.as_os_str().to_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    if !matches!(
        rel.file_name().and_then(|name| name.to_str()),
        Some("mod.rs" | "lib.rs" | "main.rs")
    ) && let Some(stem) = rel.file_stem().and_then(|stem| stem.to_str())
    {
        segments.push(stem.to_owned());
    }
    segments
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn skip_spaces(chars: &[char], mut at: usize) -> usize {
    while at < chars.len() && chars[at] == ' ' {
        at += 1;
    }
    at
}

fn read_ident(chars: &[char], at: usize) -> (String, usize) {
    let mut name = String::new();
    let mut i = at;
    while i < chars.len() && is_ident_char(chars[i]) {
        name.push(chars[i]);
        i += 1;
    }
    (name, i)
}

fn word_at(chars: &[char], at: usize, word: &str) -> bool {
    let needle: Vec<char> = word.chars().collect();
    chars.get(at..at + needle.len()) == Some(needle.as_slice())
        && !chars
            .get(at + needle.len())
            .is_some_and(|c| is_ident_char(*c))
}

fn matching_brace(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < chars.len() {
        match chars[i] {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn split_top(chars: &[char]) -> Vec<&[char]> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (index, c) in chars.iter().enumerate() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&chars[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&chars[start..]);
    parts
}

fn parse_tree(chars: &[char], prefix: &[String]) -> Vec<Vec<String>> {
    let at = skip_spaces(chars, 0);
    if at >= chars.len() {
        return Vec::new();
    }
    if chars[at] == '{' {
        let end = matching_brace(chars, at).unwrap_or(chars.len());
        let mut out = Vec::new();
        for item in split_top(&chars[at + 1..end]) {
            out.extend(parse_tree(item, prefix));
        }
        return out;
    }
    if chars[at] == '*' {
        return vec![prefix.to_vec()];
    }
    let (name, next) = read_ident(chars, at);
    let mut current = prefix.to_vec();
    if name != "self" && !name.is_empty() {
        current.push(name);
    }
    let rest = skip_spaces(chars, next);
    if word_at(chars, rest, "as") {
        return vec![current];
    }
    if chars.get(rest) == Some(&':') && chars.get(rest + 1) == Some(&':') {
        return parse_tree(&chars[rest + 2..], &current);
    }
    vec![current]
}

#[derive(Debug, Clone)]
struct InlineSpan {
    open: usize,
    close: usize,
    name: String,
}

fn mod_brace_at(chars: &[char], at: usize) -> Option<(usize, String)> {
    if !word_at(chars, at, "mod") || at > 0 && is_ident_char(chars[at - 1]) {
        return None;
    }
    let (name, next) = read_ident(chars, skip_spaces(chars, at + 3));
    let brace = skip_spaces(chars, next);
    (!name.is_empty() && chars.get(brace) == Some(&'{')).then_some((brace, name))
}

fn inline_spans(chars: &[char]) -> Vec<InlineSpan> {
    let mut spans = Vec::new();
    let mut at = 0usize;
    while at < chars.len() {
        match mod_brace_at(chars, at) {
            Some((brace, name)) => {
                if let Some(close) = matching_brace(chars, brace) {
                    spans.push(InlineSpan {
                        open: brace,
                        close,
                        name,
                    });
                }
                at = brace + 1;
            }
            None => at += 1,
        }
    }
    spans
}

fn inline_chain(spans: &[InlineSpan], at: usize) -> Vec<String> {
    spans
        .iter()
        .filter(|span| span.open < at && at < span.close)
        .map(|span| span.name.clone())
        .collect()
}

fn preceded_by_ident_or_colon(chars: &[char], at: usize) -> bool {
    at > 0 && (is_ident_char(chars[at - 1]) || chars[at - 1] == ':')
}

fn crate_paths(chars: &[char]) -> Vec<(usize, Vec<String>)> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < chars.len() {
        if word_at(chars, at, "crate") && !preceded_by_ident_or_colon(chars, at) {
            let sep = skip_spaces(chars, at + 5);
            if chars.get(sep) == Some(&':') && chars.get(sep + 1) == Some(&':') {
                for target in parse_tree(&chars[sep + 2..], &[]) {
                    out.push((at, target));
                }
                at = sep + 2;
                continue;
            }
        }
        at += 1;
    }
    out
}

fn compact_chars(text: &str) -> Vec<char> {
    let view = crate::code_view::code_view(text);
    crate::code_view::compact_code_view(&view).chars().collect()
}

fn resolve(known: &BTreeSet<Vec<String>>, target: &[String]) -> Option<Vec<String>> {
    (1..=target.len()).rev().find_map(|len| {
        known
            .contains(&target[..len])
            .then(|| target[..len].to_vec())
    })
}

struct Prepared {
    module: Vec<String>,
    chars: Vec<char>,
    spans: Vec<InlineSpan>,
}

fn prepare(units: &[SourceUnit]) -> Vec<Prepared> {
    units
        .iter()
        .map(|unit| {
            let chars = compact_chars(&unit.text);
            let spans = inline_spans(&chars);
            Prepared {
                module: unit.module.clone(),
                chars,
                spans,
            }
        })
        .collect()
}

fn known_modules(prepared: &[Prepared]) -> BTreeSet<Vec<String>> {
    let mut known: BTreeSet<Vec<String>> =
        prepared.iter().map(|unit| unit.module.clone()).collect();
    for unit in prepared {
        for span in &unit.spans {
            let mut module = unit.module.clone();
            module.extend(inline_chain(&unit.spans, span.open));
            module.push(span.name.clone());
            known.insert(module);
        }
    }
    known
}

fn push_edge(
    edges: &mut BTreeSet<ModuleEdge>,
    known: &BTreeSet<Vec<String>>,
    src: Vec<String>,
    target: &[String],
) {
    if src.is_empty() {
        return;
    }
    if let Some(dst) = resolve(known, target)
        && dst != src
    {
        edges.insert((src, dst));
    }
}

/// Every `crate::` edge between the units, comments/strings/test code already
/// removed by the code view; the root module and self-edges do not count.
pub fn module_edges(units: &[SourceUnit]) -> BTreeSet<ModuleEdge> {
    let prepared = prepare(units);
    let known = known_modules(&prepared);
    let mut edges = BTreeSet::new();
    for unit in &prepared {
        for (at, target) in crate_paths(&unit.chars) {
            let mut src = unit.module.clone();
            src.extend(inline_chain(&unit.spans, at));
            push_edge(&mut edges, &known, src, &target);
        }
    }
    edges
}

#[cfg(test)]
#[path = "cycles_tests.rs"]
mod tests;
