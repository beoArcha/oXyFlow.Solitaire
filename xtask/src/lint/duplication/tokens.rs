//! Production-token lexer for the duplication rule.

use ra_ap_rustc_lexer::{FrontmatterAllowed, LiteralKind, TokenKind, tokenize};

/// Length of the sliding token window.
pub(super) const WINDOW_TOKENS: usize = 25;
const STR_TOKEN: &str = "\0str";
const CHAR_TOKEN: &str = "\0char";
const FNV_OFFSET_A: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_OFFSET_B: u64 = 0x8422_2325_cbf2_9ce4;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
const WINDOW_MIX_A: u64 = 0x9e37_79b9_7f4a_7c15;
const WINDOW_MIX_B: u64 = 0xc2b2_ae3d_27d4_eb4f;
const CFG_TEST_ATTR: [&str; 7] = ["#", "[", "cfg", "(", "test", ")", "]"];
const MULTI_CHAR_OPS: &[&str] = &[
    "..=", "<<=", ">>=", "::", "->", "=>", "..", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=",
    "*=", "/=", "%=", "&=", "|=", "^=", "<<", ">>",
];

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct WindowHash {
    pub(super) a: u64,
    pub(super) b: u64,
}

pub(super) fn tokenize_source(text: &str) -> Option<(usize, usize, Vec<WindowHash>)> {
    let raw = lex(text);
    let mut marks = Vec::new();
    for token in &raw {
        if marks.len() <= token.end_line {
            marks.resize(token.end_line + 1, false);
        }
        for mark in &mut marks[token.line..=token.end_line] {
            *mark = true;
        }
    }
    let kept = without_cfg_test(&raw);
    let tokens = normalize(&kept, text);
    if tokens.is_empty() {
        return None;
    }
    let hashes: Vec<(u64, u64)> = tokens
        .iter()
        .map(|token| {
            (
                hash_bytes(token.as_bytes(), FNV_OFFSET_A),
                hash_bytes(token.as_bytes(), FNV_OFFSET_B),
            )
        })
        .collect();
    let windows = if hashes.len() >= WINDOW_TOKENS {
        (0..=hashes.len() - WINDOW_TOKENS)
            .map(|start| {
                let mut a = 0u64;
                let mut b = 0u64;
                for &(ta, tb) in &hashes[start..start + WINDOW_TOKENS] {
                    a = a.wrapping_mul(WINDOW_MIX_A).wrapping_add(ta);
                    b = b.wrapping_mul(WINDOW_MIX_B).wrapping_add(tb);
                }
                WindowHash { a, b }
            })
            .collect()
    } else {
        Vec::new()
    };
    let lines = marks.iter().filter(|&&mark| mark).count();
    Some((tokens.len(), lines, windows))
}

#[derive(Clone, Copy)]
struct LexToken<'a> {
    kind: TokenKind,
    start: usize,
    end: usize,
    line: usize,
    end_line: usize,
    text: &'a str,
}

fn lex(text: &str) -> Vec<LexToken<'_>> {
    let mut tokens = Vec::new();
    let mut offset = 0usize;
    let mut line = 0usize;
    for token in tokenize(text, FrontmatterAllowed::No) {
        let end = offset + token.len as usize;
        let slice = &text[offset..end];
        let newlines = slice.bytes().filter(|byte| *byte == b'\n').count();
        if !is_ignored(token.kind) {
            tokens.push(LexToken {
                kind: token.kind,
                start: offset,
                end,
                line,
                end_line: line + newlines,
                text: slice,
            });
        }
        line += newlines;
        offset = end;
    }
    tokens
}

fn is_ignored(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Whitespace
            | TokenKind::LineComment { .. }
            | TokenKind::BlockComment { .. }
            | TokenKind::Eof
            | TokenKind::Frontmatter { .. }
    )
}

fn without_cfg_test<'a>(raw: &[LexToken<'a>]) -> Vec<LexToken<'a>> {
    let mut kept = Vec::new();
    let mut index = 0;
    while index < raw.len() {
        if is_cfg_test_attr(raw, index) {
            index = skip_item(raw, index + CFG_TEST_ATTR.len());
            continue;
        }
        kept.push(raw[index]);
        index += 1;
    }
    kept
}

fn is_cfg_test_attr(raw: &[LexToken<'_>], index: usize) -> bool {
    CFG_TEST_ATTR
        .iter()
        .enumerate()
        .all(|(offset, text)| raw.get(index + offset).is_some_and(|t| t.text == *text))
}

fn skip_item(raw: &[LexToken<'_>], start: usize) -> usize {
    let mut depth = 0usize;
    let mut index = start;
    while index < raw.len() {
        let text = raw[index].text;
        match text {
            "{" | "(" | "[" => depth += 1,
            "}" | ")" | "]" => {
                depth = depth.saturating_sub(1);
                if depth == 0 && text == "}" {
                    index += 1;
                    if raw.get(index).is_some_and(|token| token.text == ";") {
                        index += 1;
                    }
                    return index;
                }
            }
            ";" if depth == 0 => return index + 1,
            _ => {}
        }
        index += 1;
    }
    index
}

fn normalize<'a>(raw: &[LexToken<'a>], text: &'a str) -> Vec<&'a str> {
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < raw.len() {
        let mut matched = None;
        if is_punct(raw[index]) {
            for count in [3usize, 2] {
                let Some(slice) = raw.get(index..index + count) else {
                    continue;
                };
                if slice.iter().all(|token| is_punct(*token))
                    && slice.windows(2).all(|pair| pair[0].end == pair[1].start)
                    && MULTI_CHAR_OPS.contains(&&text[slice[0].start..slice[count - 1].end])
                {
                    matched = Some(count);
                    break;
                }
            }
        }
        if let Some(count) = matched {
            tokens.push(&text[raw[index].start..raw[index + count - 1].end]);
            index += count;
        } else {
            tokens.push(placeholder(&raw[index]));
            index += 1;
        }
    }
    tokens
}

fn is_punct(token: LexToken<'_>) -> bool {
    token.text.len() == 1 && token.text.as_bytes()[0].is_ascii_punctuation()
}

fn placeholder<'a>(token: &LexToken<'a>) -> &'a str {
    match token.kind {
        TokenKind::Literal { kind, .. } => match kind {
            LiteralKind::Str { .. }
            | LiteralKind::ByteStr { .. }
            | LiteralKind::CStr { .. }
            | LiteralKind::RawStr { .. }
            | LiteralKind::RawByteStr { .. }
            | LiteralKind::RawCStr { .. } => STR_TOKEN,
            LiteralKind::Char { .. } | LiteralKind::Byte { .. } => CHAR_TOKEN,
            LiteralKind::Int { .. } | LiteralKind::Float { .. } => token.text,
        },
        _ => token.text,
    }
}

fn hash_bytes(bytes: &[u8], seed: u64) -> u64 {
    bytes.iter().fold(seed, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
    })
}
