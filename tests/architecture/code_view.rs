//! A code view of a Rust source file: comments, strings and char literals
//! blanked, `#[cfg(test)]` modules blanked, lines preserved.

use std::path::Path;

/// True for files that only test code lives in.
pub fn is_test_file(path: &Path) -> bool {
    let in_test_dir = path.components().any(|component| {
        matches!(
            component.as_os_str().to_str(),
            Some("tests" | "test_support")
        )
    });
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    in_test_dir || name == "tests.rs" || name.ends_with("_tests.rs") || name.ends_with("_test.rs")
}

/// The code view of `text`: lines and characters are preserved, non-code is
/// blanked to single-byte spaces (so the UTF-8 byte length can shrink when
/// comments or literals hold multi-byte characters). Nothing downstream uses
/// byte offsets into the original text; only lines and contents matter.
pub fn code_view(text: &str) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    blank_non_code(&mut chars);
    blank_cfg_test_modules(&mut chars);
    chars.into_iter().collect()
}

/// Like [`code_view`], with the functions, imports and constants under `#[cfg(test)]` blanked too.
pub fn code_view_without_test_items(text: &str) -> String {
    let mut chars: Vec<char> = code_view(text).chars().collect();
    blank_cfg_test(&mut chars, cfg_test_any_item_end);
    chars.into_iter().collect()
}

/// The string literals of `text` as they are written, each with its 1-based line. Comments and
/// what `#[cfg(test)]` guards do not count.
pub fn string_literals(text: &str) -> Vec<(usize, String)> {
    /// Stands for a literal while the modules around it are blanked.
    const LITERAL: char = '\u{1}';
    let raw: Vec<char> = text.chars().collect();
    let mut chars = raw.clone();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        let (here, next) = pair(&chars, i);
        if here == '/' && next == '/' {
            blank_line_comment(&mut chars, &mut i);
        } else if here == '/' && next == '*' {
            blank_block_comment(&mut chars, &mut i);
        } else if here == '\'' && is_char_literal(&chars, i) {
            blank_char_literal(&mut chars, &mut i);
        } else if let Some(hashes) = raw_string_hashes(&chars, i) {
            blank_raw_string(&mut chars, &mut i, hashes);
            chars[start] = LITERAL;
            spans.push(start..i);
        } else if here == '"' {
            blank_string(&mut chars, &mut i);
            chars[start] = LITERAL;
            spans.push(start..i);
        } else {
            i += 1;
        }
    }
    blank_cfg_test_modules(&mut chars);
    blank_cfg_test(&mut chars, cfg_test_any_item_end);
    spans
        .into_iter()
        .filter(|span| chars[span.start] == LITERAL)
        .map(|span| {
            let line = raw[..span.start].iter().filter(|c| **c == '\n').count() + 1;
            let end = span.end.min(raw.len());
            (line, raw[span.start..end].iter().collect())
        })
        .collect()
}

/// The module names declared out-of-line under `#[cfg(test)]` in `text`
/// (`#[cfg(test)] mod name;`), each with its `#[path = "..."]` value when the
/// declaration carries one, ignoring comments and strings.
pub fn cfg_test_mod_declarations(text: &str) -> Vec<(String, Option<String>)> {
    let raw: Vec<char> = text.chars().collect();
    let mut chars = raw.clone();
    blank_non_code(&mut chars);
    let mut declarations = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '#'
            && chars.get(i + 1) == Some(&'[')
            && is_cfg_test(&chars, i)
            && let Some((name, mod_at)) = cfg_test_mod_declaration_name(&chars, i)
        {
            let path = path_attribute(&raw, i, mod_at)
                .or_else(|| previous_path_attribute(&raw, &chars, i));
            declarations.push((name, path));
        }
        i += 1;
    }
    declarations
}

fn cfg_test_mod_declaration_name(chars: &[char], hash: usize) -> Option<(String, usize)> {
    let (mod_at, _, mut j) = after_cfg_test_mod(chars, hash)?;
    let mut name = String::new();
    while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
        name.push(chars[j]);
        j += 1;
    }
    j = skip_whitespace(chars, j);
    (chars.get(j) == Some(&';')).then_some((name, mod_at))
}

/// The `#[path = "..."]` value between `from` and `to` in the raw text.
fn path_attribute(raw: &[char], from: usize, to: usize) -> Option<String> {
    let segment: String = raw[from..to].iter().collect();
    extract_path_value(&segment)
}

fn extract_path_value(segment: &str) -> Option<String> {
    let at = segment.find("#[path")?;
    let rest = &segment[at..];
    let open = rest.find('"')?;
    let close = rest[open + 1..].find('"')? + open + 1;
    Some(rest[open + 1..close].to_string())
}

/// The `#[path = "..."]` value of the attribute immediately before the
/// attribute at `hash` in the blanked view (the `#[path]`-first order).
fn previous_path_attribute(raw: &[char], blanked: &[char], hash: usize) -> Option<String> {
    let mut end = hash;
    while end > 0 && blanked[end - 1].is_whitespace() {
        end -= 1;
    }
    if blanked.get(end.wrapping_sub(1)) != Some(&']') {
        return None;
    }
    let mut depth = 0usize;
    let mut start = end;
    let mut pos = end;
    while pos > 0 {
        pos -= 1;
        match blanked[pos] {
            ']' => depth += 1,
            '[' => {
                depth -= 1;
                if depth == 0 {
                    start = pos;
                    break;
                }
            }
            _ => {}
        }
    }
    let from = if start > 0 && blanked[start - 1] == '#' {
        start - 1
    } else {
        start
    };
    let segment: String = raw[from..end].iter().collect();
    extract_path_value(&segment)
}

fn after_cfg_test_mod(chars: &[char], hash: usize) -> Option<(usize, usize, usize)> {
    let mut j = skip_past_attribute(chars, hash);
    j = skip_whitespace(chars, j);
    while chars.get(j) == Some(&'#') && chars.get(j + 1) == Some(&'[') {
        j = skip_whitespace(chars, skip_past_attribute(chars, j));
    }
    j = skip_visibility(chars, j);
    if !word_at(chars, j, "mod") {
        return None;
    }
    let mod_at = j;
    j = skip_whitespace(chars, j + "mod".len());
    Some((mod_at, j, j))
}

/// Past an optional visibility modifier (`pub`, `pub(crate)`, …) at `j`.
fn skip_visibility(chars: &[char], mut j: usize) -> usize {
    if word_at(chars, j, "pub") {
        j = skip_whitespace(chars, j + "pub".len());
        if chars.get(j) == Some(&'(') {
            let mut depth = 0;
            while j < chars.len() {
                match chars[j] {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                j += 1;
                if depth == 0 {
                    break;
                }
            }
        }
        j = skip_whitespace(chars, j);
    }
    j
}

/// The first-segment members of every grouped `std::{...}` import in a compact view.
pub fn std_group_members(compact: &str) -> Vec<String> {
    let chars: Vec<char> = compact.chars().collect();
    let needle: Vec<char> = "std::{".chars().collect();
    let mut members = Vec::new();
    let mut i = 0;
    while i + needle.len() <= chars.len() {
        if chars[i..i + needle.len()] == needle[..] {
            let start = i + needle.len();
            let mut depth = 1;
            let mut j = start;
            while j < chars.len() && depth > 0 {
                match chars[j] {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            let inner: String = chars[start..j - 1].iter().collect();
            for part in inner.split(',') {
                let member = part
                    .split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .split("::")
                    .next()
                    .unwrap_or_default();
                if !member.is_empty() {
                    members.push(member.to_string());
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    members
}

/// `view` with whitespace around punctuation removed and every other
/// whitespace run (line breaks included) collapsed to one space, so spaced
/// (`std :: fs`), split (`std::` newline `fs`) and grouped (`std::{fs}`) forms
/// match the same patterns as the compact ones.
pub fn compact_code_view(view: &str) -> String {
    compact_code_view_lines(view).0
}

/// Like [`compact_code_view`], plus the original 1-based line of every output
/// character, so a match in the compact text still names its source line.
pub fn compact_code_view_lines(view: &str) -> (String, Vec<usize>) {
    let is_ws = |c: char| matches!(c, ' ' | '\t' | '\n' | '\r');
    let chars: Vec<char> = view.chars().collect();
    let mut out = String::new();
    let mut lines: Vec<usize> = Vec::new();
    let mut line = 1usize;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_ws(c) {
            let prev = out.chars().last();
            let next = chars[i..].iter().copied().find(|ch| !is_ws(*ch));
            let punct =
                |o: Option<char>| matches!(o, Some(':' | '!' | '{' | '}' | ',' | '(' | ')'));
            if !(punct(prev) || punct(next)) {
                out.push(' ');
                lines.push(line);
            }
            while i < chars.len() && is_ws(chars[i]) {
                if chars[i] == '\n' {
                    line += 1;
                }
                i += 1;
            }
        } else {
            out.push(c);
            lines.push(line);
            i += 1;
        }
    }
    (out, lines)
}

fn pair(chars: &[char], i: usize) -> (char, char) {
    (
        chars.get(i).copied().unwrap_or_default(),
        chars.get(i + 1).copied().unwrap_or_default(),
    )
}

fn preceded_by_ident(chars: &[char], i: usize) -> bool {
    i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_')
}

fn blank_non_code(chars: &mut [char]) {
    let mut i = 0;
    while i < chars.len() {
        let (here, next) = pair(chars, i);
        if here == '/' && next == '/' {
            blank_line_comment(chars, &mut i);
        } else if here == '/' && next == '*' {
            blank_block_comment(chars, &mut i);
        } else if let Some(hashes) = raw_string_hashes(chars, i) {
            blank_raw_string(chars, &mut i, hashes);
        } else if here == '"' {
            blank_string(chars, &mut i);
        } else if here == '\'' && is_char_literal(chars, i) {
            blank_char_literal(chars, &mut i);
        } else {
            i += 1;
        }
    }
}

/// The hash count when a raw string starts at `i` (`r"…"`, `br#"…"#`, `cr#"…"#`, …).
fn raw_string_hashes(chars: &[char], i: usize) -> Option<usize> {
    if preceded_by_ident(chars, i) {
        return None;
    }
    let mut j = i;
    if matches!(chars.get(j), Some(&'b' | &'c')) {
        j += 1;
    }
    if chars.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let mut hashes = 0;
    while chars.get(j) == Some(&'#') {
        hashes += 1;
        j += 1;
    }
    (chars.get(j) == Some(&'"')).then_some(hashes)
}

fn blank(chars: &mut [char], i: &mut usize) {
    if *i < chars.len() && chars[*i] != '\n' {
        chars[*i] = ' ';
    }
    *i += 1;
}

fn blank_line_comment(chars: &mut [char], i: &mut usize) {
    while *i < chars.len() && chars[*i] != '\n' {
        blank(chars, i);
    }
}

fn blank_block_comment(chars: &mut [char], i: &mut usize) {
    let mut depth = 0;
    while *i < chars.len() {
        let (here, next) = pair(chars, *i);
        if here == '/' && next == '*' {
            depth += 1;
            blank(chars, i);
            blank(chars, i);
        } else if here == '*' && next == '/' {
            depth -= 1;
            blank(chars, i);
            blank(chars, i);
            if depth == 0 {
                return;
            }
        } else {
            blank(chars, i);
        }
    }
}

fn blank_string(chars: &mut [char], i: &mut usize) {
    blank(chars, i);
    while *i < chars.len() {
        let current = chars[*i];
        blank(chars, i);
        if current == '\\' {
            blank(chars, i);
        } else if current == '"' {
            return;
        }
    }
}

fn blank_raw_string(chars: &mut [char], i: &mut usize, hashes: usize) {
    if matches!(chars.get(*i), Some(&'b' | &'c')) {
        blank(chars, i);
    }
    blank(chars, i);
    for _ in 0..=hashes {
        blank(chars, i);
    }
    while *i < chars.len() {
        let current = chars[*i];
        blank(chars, i);
        if current == '"' && (0..hashes).all(|k| chars.get(*i + k) == Some(&'#')) {
            for _ in 0..hashes {
                blank(chars, i);
            }
            return;
        }
    }
}

/// A `'` opens a char literal when an escape or one char and a closing `'` follow;
/// anything else is a lifetime.
fn is_char_literal(chars: &[char], i: usize) -> bool {
    match (chars.get(i + 1), chars.get(i + 2)) {
        (Some('\\'), _) => true,
        (Some(&c), Some(&'\'')) => c != '\'',
        _ => false,
    }
}

fn blank_char_literal(chars: &mut [char], i: &mut usize) {
    blank(chars, i);
    while *i < chars.len() {
        let current = chars[*i];
        blank(chars, i);
        if current == '\\' {
            blank(chars, i);
        } else if current == '\'' {
            return;
        }
    }
}

fn blank_cfg_test_modules(chars: &mut [char]) {
    blank_cfg_test(chars, cfg_test_item_end);
}

/// Blanks every `#[cfg(test)]` item that `item_end` finds the end of.
fn blank_cfg_test(chars: &mut [char], item_end: fn(&[char], usize) -> Option<usize>) {
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '#'
            && chars.get(i + 1) == Some(&'[')
            && is_cfg_test(chars, i)
            && let Some(end) = item_end(chars, i)
        {
            for slot in &mut chars[i..=end] {
                if *slot != '\n' {
                    *slot = ' ';
                }
            }
            i = end + 1;
        } else {
            i += 1;
        }
    }
}

/// The attribute at `hash` (a `#[` position) compacted is `cfg(test)`, or
/// `cfg(all(...))` with a top-level argument exactly `test`.
fn is_cfg_test(chars: &[char], hash: usize) -> bool {
    let mut compact = String::new();
    let mut j = hash + 2;
    let mut depth = 1;
    while j < chars.len() && depth > 0 {
        match chars[j] {
            '[' => depth += 1,
            ']' => depth -= 1,
            c if !c.is_whitespace() => compact.push(c),
            _ => {}
        }
        j += 1;
    }
    if compact == "cfg(test)" {
        return true;
    }
    let Some(inner) = compact
        .strip_prefix("cfg(all(")
        .and_then(|rest| rest.strip_suffix("))"))
    else {
        return false;
    };
    top_level_parts(inner).iter().any(|part| part == &"test")
}

/// The comma-separated parts of `inner` at parenthesis depth zero.
fn top_level_parts(inner: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (index, c) in inner.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&inner[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&inner[start..]);
    parts
}

/// The last index of the item a `#[cfg(test)]` at `hash` guards: the matching
/// `}` of a `mod name { … }` (following attributes skipped), or the `;` of a
/// `mod name;` declaration. Other items return `None`.
fn cfg_test_item_end(chars: &[char], hash: usize) -> Option<usize> {
    let (_, _, mut j) = after_cfg_test_mod(chars, hash)?;
    while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
        j += 1;
    }
    j = skip_whitespace(chars, j);
    match chars.get(j) {
        Some(';') => Some(j),
        Some('{') => matching_brace(chars, j),
        _ => None,
    }
}

/// The last index of the function, import or constant that a `#[cfg(test)]` at `hash` guards.
fn cfg_test_any_item_end(chars: &[char], hash: usize) -> Option<usize> {
    let mut j = skip_whitespace(chars, skip_past_attribute(chars, hash));
    while chars.get(j) == Some(&'#') && chars.get(j + 1) == Some(&'[') {
        j = skip_whitespace(chars, skip_past_attribute(chars, j));
    }
    j = skip_visibility(chars, j);
    let import = word_at(chars, j, "use");
    if !import
        && !["fn", "const", "static"]
            .iter()
            .any(|word| word_at(chars, j, word))
    {
        return None;
    }
    let mut depth = 0usize;
    while let Some(c) = chars.get(j) {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            ';' if depth == 0 => return Some(j),
            '{' if depth == 0 && !import => return matching_brace(chars, j),
            _ => {}
        }
        j += 1;
    }
    None
}

fn skip_past_attribute(chars: &[char], hash: usize) -> usize {
    let mut j = hash + 2;
    let mut depth = 1;
    while j < chars.len() && depth > 0 {
        match chars[j] {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
        j += 1;
    }
    j
}

fn skip_whitespace(chars: &[char], mut j: usize) -> usize {
    while j < chars.len() && chars[j].is_whitespace() {
        j += 1;
    }
    j
}

fn word_at(chars: &[char], j: usize, word: &str) -> bool {
    let word: Vec<char> = word.chars().collect();
    chars.get(j..j + word.len()) == Some(word.as_slice())
        && !chars
            .get(j + word.len())
            .is_some_and(|c| c.is_alphanumeric() || *c == '_')
}

fn matching_brace(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0;
    let mut j = open;
    while j < chars.len() {
        match chars[j] {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{
        cfg_test_mod_declarations, code_view, compact_code_view, compact_code_view_lines,
        is_test_file, std_group_members,
    };
    use std::path::Path;

    fn hides(before: &str, needle: &str) {
        assert!(
            !code_view(before).contains(needle),
            "code view of {before:?} still contains {needle:?}"
        );
    }

    fn keeps(before: &str, needle: &str) {
        assert!(
            code_view(before).contains(needle),
            "code view of {before:?} lost {needle:?}"
        );
    }

    #[test]
    fn line_comment_is_blanked_but_code_stays() {
        let source = "let kept = 1; // std::fs\nlet also_kept = 2;";
        hides(source, "std::fs");
        keeps(source, "let kept");
        keeps(source, "let also_kept");
    }

    #[test]
    fn nested_block_comment_is_blanked_to_its_end() {
        let source = "/* outer /* std::fs */ std::io */ let kept = 1;";
        hides(source, "std::fs");
        hides(source, "std::io");
        keeps(source, "let kept");
    }

    #[test]
    fn string_literals_are_blanked() {
        let source = "let text = \"std::fs\"; let kept = 1;";
        hides(source, "std::fs");
        keeps(source, "let kept");
        let escaped = "let text = \"a \\\" std::io\"; let kept = 1;";
        hides(escaped, "std::io");
        keeps(escaped, "let kept");
    }

    #[test]
    fn raw_strings_are_blanked() {
        let source = "let text = r#\"std::fs\"#; let kept = 1;";
        hides(source, "std::fs");
        keeps(source, "let kept");
        let hashes = "let text = r##\"a \"# std::io\"##; let kept = 1;";
        hides(hashes, "std::io");
        keeps(hashes, "let kept");
    }

    #[test]
    fn raw_c_strings_are_blanked() {
        let source = "let text = cr#\"a \" std::fs\"#; let kept = 1;";
        hides(source, "std::fs");
        keeps(source, "let kept");
    }

    #[test]
    fn cfg_all_test_argument_positions() {
        let first =
            "#[cfg(all(test, feature = \"x\"))] mod tests { let _ = std::fs; } fn real() {}";
        hides(first, "std::fs");
        keeps(first, "fn real");
        let last = "#[cfg(all(feature = \"x\", test))] mod tests { let _ = std::io; } fn real() {}";
        hides(last, "std::io");
        keeps(last, "fn real");
        let nested = "#[cfg(all(x, any(y, test)))] mod prod { fn p() { let _ = std::net; } }";
        keeps(nested, "std::net");
        keeps(nested, "mod prod");
    }

    #[test]
    fn cfg_test_pub_module_is_blanked() {
        let source = "#[cfg(test)] pub mod tests { let _ = std::fs; } fn real() {}";
        hides(source, "std::fs");
        keeps(source, "fn real");
        let restricted = "#[cfg(test)] pub(crate) mod tests { let _ = std::io; } fn real() {}";
        hides(restricted, "std::io");
        keeps(restricted, "fn real");
    }

    #[test]
    fn lifetimes_are_code_but_char_literals_are_not() {
        let source = "fn first<'a>(value: &'a str) -> &'a str { value }";
        keeps(source, "fn first");
        keeps(source, "&'a str");
        let chars = "let quote = '\\''; let letter = 'x'; let kept = 1;";
        keeps(chars, "let kept");
        hides(chars, "''");
    }

    #[test]
    fn cfg_test_module_is_blanked() {
        let source =
            "fn real() {}\n#[cfg(test)]\nmod tests { fn t() { let _ = std::fs; } }\nfn after() {}";
        hides(source, "std::fs");
        keeps(source, "fn real");
        keeps(source, "fn after");
        let spaced = "#[cfg ( test )] mod tests { let _ = std::io; } fn real() {}";
        hides(spaced, "std::io");
        keeps(spaced, "fn real");
    }

    #[test]
    fn line_numbers_are_preserved() {
        let source = "// std::fs\n/* std::io */\nlet kept = 1; // std::net";
        let view = code_view(source);
        let lines: Vec<&str> = view.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[2].contains("let kept"), "third line: {}", lines[2]);
        assert!(!lines[0].contains("std::fs"));
        assert!(!lines[1].contains("std::io"));
    }

    #[test]
    fn compact_view_finds_spaced_and_grouped_imports() {
        let spaced = compact_code_view(&code_view("use std :: fs;\nfn real() {}"));
        assert!(spaced.contains("std::fs"), "compact view: {spaced}");
        let grouped = compact_code_view(&code_view("use std :: { fs, io };\nfn real() {}"));
        let members = std_group_members(&grouped);
        assert_eq!(members, ["fs", "io"], "compact view: {grouped}");
        assert!(grouped.contains("fn real"), "compact view: {grouped}");
    }

    #[test]
    fn compact_view_joins_imports_split_across_lines() {
        let spaced = compact_code_view(&code_view("use std::\n    fs;\nfn real() {}"));
        assert!(spaced.contains("std::fs"), "compact view: {spaced}");
        let grouped =
            compact_code_view(&code_view("use std::{\n    fs,\n    io,\n};\nfn real() {}"));
        assert_eq!(
            std_group_members(&grouped),
            ["fs", "io"],
            "compact view: {grouped}"
        );
        let (compact, lines) =
            compact_code_view_lines(&code_view("let a = 1;\nuse std::\n    fs;"));
        let at = compact.find("std::fs").expect("spaced import over lines");
        let char_at = compact[..at].chars().count();
        assert_eq!(lines[char_at], 2, "compact view: {compact}");
    }

    #[test]
    fn cfg_test_mod_declarations_collect_path_attribute_in_both_orders() {
        let after = "#[cfg(test)]\n#[path = \"x_tests.rs\"]\nmod tests;";
        assert_eq!(
            cfg_test_mod_declarations(after),
            [("tests".to_string(), Some("x_tests.rs".to_string()))]
        );
        let before = "#[path = \"x_tests.rs\"]\n#[cfg(test)]\nmod tests;";
        assert_eq!(
            cfg_test_mod_declarations(before),
            [("tests".to_string(), Some("x_tests.rs".to_string()))]
        );
    }

    #[test]
    fn test_files_are_recognised_by_path() {
        assert!(is_test_file(Path::new("crates/tui/src/app/deals_tests.rs")));
        assert!(is_test_file(Path::new(
            "crates/core/src/games/mod/tests.rs"
        )));
        assert!(is_test_file(Path::new("a/test_support/harness.rs")));
        assert!(is_test_file(Path::new(
            "crates/tui/src/screens/board/tests/yukon.rs"
        )));
        assert!(!is_test_file(Path::new("crates/core/src/lib.rs")));
        assert!(!is_test_file(Path::new("crates/tui/src/widgets/logo.rs")));
    }
}
