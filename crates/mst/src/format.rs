//! Canonical formatter for valid `.mst` music sheets.

use crate::headers::is_header_keyword;
use crate::problems::Problem;
use crate::tokens::{CommentedStatement, Token, TokenKind, tokenize_with_comments};

const MAX_LINE_COLUMNS: usize = 100;
const HEADER_ORDER: [&str; 9] = [
    "mst",
    "title",
    "description",
    "kind",
    "tags",
    "tempo",
    "time",
    "parts",
    "order",
];

/// Formats valid `.mst` text canonically while preserving comments and item spellings.
///
/// Invalid sheets are never rewritten and return their parse problems.
pub fn format(text: &str) -> Result<String, Vec<Problem>> {
    let sheet = crate::parse(text)?;
    let tokenized = tokenize_with_comments(text);
    let split_idx = tokenized
        .statements
        .iter()
        .position(|cs| {
            cs.stmt
                .tokens
                .first()
                .and_then(Token::as_word)
                .is_none_or(|w| !is_header_keyword(w))
        })
        .unwrap_or(tokenized.statements.len());

    let (header_stmts, body_stmts) = tokenized.statements.split_at(split_idx);
    let pad_width = sheet
        .parts
        .iter()
        .map(|p| p.name.chars().count())
        .max()
        .unwrap_or(0);
    let is_timed = sheet.time.is_some();

    let mut out = String::with_capacity(text.len());
    write_headers(header_stmts, &mut out);
    write_body(body_stmts, pad_width, is_timed, &mut out);
    write_comments(&tokenized.trailing_comments, &mut out);
    Ok(out)
}

fn write_headers(header_stmts: &[CommentedStatement], out: &mut String) {
    for key in HEADER_ORDER {
        let Some(cs) = header_stmts
            .iter()
            .find(|cs| cs.stmt.tokens.first().and_then(Token::as_word) == Some(key))
        else {
            continue;
        };
        write_comments(&cs.leading_comments, out);
        write_spaced_tokens(&cs.stmt.tokens, out);
        out.push('\n');
    }
}

fn write_body(
    body_stmts: &[CommentedStatement],
    pad_width: usize,
    is_timed: bool,
    out: &mut String,
) {
    for cs in body_stmts {
        let first_word = cs
            .stmt
            .tokens
            .first()
            .and_then(Token::as_word)
            .unwrap_or("");
        if first_word == "section" {
            out.push('\n');
            write_comments(&cs.leading_comments, out);
            write_spaced_tokens(&cs.stmt.tokens, out);
            out.push('\n');
            continue;
        }
        write_comments(&cs.leading_comments, out);
        if is_timed {
            write_timed_part_line(first_word, &cs.stmt.tokens[1..], pad_width, out);
        } else {
            write_free_part_line(first_word, &cs.stmt.tokens[1..], pad_width, out);
        }
    }
}

fn write_comments(comments: &[String], out: &mut String) {
    for comment in comments {
        out.push_str(comment);
        out.push('\n');
    }
}

fn write_spaced_tokens(tokens: &[Token], out: &mut String) {
    for (idx, tok) in tokens.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        push_token(tok, out);
    }
}

fn push_token(tok: &Token, out: &mut String) {
    match &tok.kind {
        TokenKind::Word(word) => out.push_str(word),
        TokenKind::Quoted(text) => {
            out.push('"');
            out.push_str(text);
            out.push('"');
        }
        TokenKind::UnclosedQuote(text) => {
            out.push('"');
            out.push_str(text);
        }
        TokenKind::Pipe => out.push('|'),
    }
}

fn format_bar_tokens(tokens: &[Token]) -> String {
    let mut bar = String::new();
    write_spaced_tokens(tokens, &mut bar);
    bar
}

fn write_free_part_line(part_name: &str, items: &[Token], pad_width: usize, out: &mut String) {
    let prefix = format!("{part_name:<pad_width$}");
    out.push_str(&prefix);
    for tok in items {
        out.push(' ');
        push_token(tok, out);
    }
    out.push('\n');
}

fn write_timed_part_line(part_name: &str, rest: &[Token], pad_width: usize, out: &mut String) {
    let prefix = format!("{part_name:<pad_width$}");
    let bars = collect_bars(rest);
    let mut line = String::new();

    for bar in bars {
        if line.is_empty() {
            line = format!("{prefix} | {bar} |");
            continue;
        }
        let addition_cols = 1 + bar.chars().count() + 2;
        if line.chars().count() + addition_cols <= MAX_LINE_COLUMNS {
            line.push(' ');
            line.push_str(&bar);
            line.push_str(" |");
        } else {
            out.push_str(&line);
            out.push('\n');
            line = format!("{prefix} | {bar} |");
        }
    }

    if !line.is_empty() {
        out.push_str(&line);
        out.push('\n');
    }
}

fn collect_bars(rest: &[Token]) -> Vec<String> {
    let pipe_indices: Vec<usize> = rest
        .iter()
        .enumerate()
        .filter_map(|(idx, tok)| (tok.kind == TokenKind::Pipe).then_some(idx))
        .collect();
    let mut bars = Vec::with_capacity(pipe_indices.len().saturating_sub(1));
    for pair in pipe_indices.windows(2) {
        bars.push(format_bar_tokens(&rest[pair[0] + 1..pair[1]]));
    }
    bars
}
