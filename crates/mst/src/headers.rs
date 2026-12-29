//! Version and header parsing for `.mst` sheets.

mod description;
mod fields;
mod time_order;

use std::collections::HashSet;

use oxysol_music::Role;

use crate::problems::{Problem, ProblemKind};
use crate::timing::TICKS_PER_WHOLE;
use crate::tokens::{Statement, Token};
use description::TextHeader;
use fields::HeaderState;

/// Maximum pitched parts allowed in one sheet (MIDI channels `0..=8` and `10..=14`).
pub const MAX_PITCHED_PARTS: usize = 14;
/// Maximum section entries allowed in an `order` header.
pub const MAX_ORDER_LEN: usize = 256;
/// Minimum allowed sheet tempo in beats per minute (BPM).
pub const MIN_TEMPO: u16 = 20;
/// Maximum allowed sheet tempo in beats per minute (BPM).
pub const MAX_TEMPO: u16 = 300;
/// Maximum length in bytes of a tag or section identifier.
const MAX_IDENT_LEN: usize = 64;

/// Supported `.mst` format version string.
const SUPPORTED_VERSION: &str = "1";

pub(crate) const HDR_MST: &str = "mst";
pub(crate) const HDR_TITLE: &str = "title";
pub(crate) const HDR_DESCRIPTION: &str = "description";
pub(crate) const HDR_KIND: &str = "kind";
pub(crate) const HDR_TAGS: &str = "tags";
pub(crate) const HDR_TEMPO: &str = "tempo";
pub(crate) const HDR_TIME: &str = "time";
pub(crate) const HDR_PARTS: &str = "parts";
pub(crate) const HDR_ORDER: &str = "order";

/// Canonical order of `.mst` header keywords, used by both the parser and formatter.
pub(crate) const HEADER_KEYWORDS: [&str; 9] = [
    HDR_MST,
    HDR_TITLE,
    HDR_DESCRIPTION,
    HDR_KIND,
    HDR_TAGS,
    HDR_TEMPO,
    HDR_TIME,
    HDR_PARTS,
    HDR_ORDER,
];

/// Keyword opening a named section in timed sheets.
pub(crate) const SECTION_KEYWORD: &str = "section";
/// Token repeating the previous bar of a part in timed sheets.
pub(crate) const REPEAT_BAR_SYMBOL: &str = "%";

const KIND_MUSIC: &str = "music";
const KIND_WIN: &str = "win";
const KIND_EFFECT: &str = "effect";

/// Sheet category declared by `kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetKind {
    Music,
    Win,
    Effect,
}

impl SheetKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Music => KIND_MUSIC,
            Self::Win => KIND_WIN,
            Self::Effect => KIND_EFFECT,
        }
    }

    pub(crate) fn from_str(s: &str) -> Option<Self> {
        match s {
            KIND_MUSIC => Some(Self::Music),
            KIND_WIN => Some(Self::Win),
            KIND_EFFECT => Some(Self::Effect),
            _ => None,
        }
    }
}

/// Time signature declared by `time <n>/<d>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSignature {
    pub numerator: u8,
    pub denominator: u8,
}

impl TimeSignature {
    pub const fn beat_ticks(self) -> u32 {
        TICKS_PER_WHOLE / (self.denominator as u32)
    }

    pub fn bar_ticks(self) -> Option<u32> {
        u32::from(self.numerator).checked_mul(self.beat_ticks())
    }
}

/// A part declared in `parts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartDecl {
    pub name: String,
    pub role: Role,
}

pub(crate) struct OrderEntry {
    pub name: String,
    pub line: usize,
    pub column: usize,
}

pub(crate) struct ParsedHeaders {
    pub title: Option<String>,
    pub description: Option<String>,
    pub kind: Option<SheetKind>,
    pub tags: Option<Vec<String>>,
    pub tempo: Option<u16>,
    pub time: Option<TimeSignature>,
    pub parts: Option<Vec<PartDecl>>,
    pub order: Option<Vec<OrderEntry>>,
    pub body_start: usize,
}

pub(crate) fn is_header_keyword(word: &str) -> bool {
    HEADER_KEYWORDS.contains(&word)
}

pub(crate) fn is_valid_ident(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_IDENT_LEN
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub(crate) fn is_plain_digits(s: &str) -> bool {
    !s.is_empty() && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit())
}

pub(crate) fn parse_part_name(name: &str) -> Result<Role, ProblemKind> {
    if let Some((base, num)) = name.split_once('_') {
        let Some(role) = Role::from_name(base) else {
            return Err(ProblemKind::UnknownRole {
                found: name.to_owned(),
            });
        };
        let valid_num = is_plain_digits(num) && num.parse::<u32>().is_ok_and(|n| n >= 1);
        if valid_num {
            Ok(role)
        } else {
            Err(ProblemKind::InvalidPartName {
                found: name.to_owned(),
            })
        }
    } else if let Some(role) = Role::from_name(name) {
        Ok(role)
    } else {
        Err(ProblemKind::UnknownRole {
            found: name.to_owned(),
        })
    }
}

pub(crate) fn parse_headers(
    statements: &[Statement],
    problems: &mut Vec<Problem>,
) -> ParsedHeaders {
    let mut state = HeaderState::default();
    let mut idx = parse_version(statements, problems);

    while let Some(stmt) = statements.get(idx) {
        let Some(word) = stmt.tokens.first().and_then(Token::as_word) else {
            break;
        };
        if !state.should_parse_as_header(word, stmt) {
            break;
        }
        state.handle_statement(word, stmt, problems);
        idx += 1;
    }

    state.finish(idx, problems)
}

fn parse_version(statements: &[Statement], problems: &mut Vec<Problem>) -> usize {
    let Some(first) = statements.first() else {
        problems.push(Problem::new(1, 1, ProblemKind::MissingVersion));
        return 0;
    };
    let Some(head) = first.tokens.first() else {
        problems.push(Problem::new(first.line, 1, ProblemKind::MissingVersion));
        return 0;
    };
    if head.as_word() != Some(HDR_MST) {
        problems.push(Problem::new(
            first.line,
            head.column,
            ProblemKind::MissingVersion,
        ));
        return 0;
    }
    if first.tokens.len() != 2 {
        problems.push(Problem::new(
            first.line,
            head.column,
            ProblemKind::InvalidVersionSyntax,
        ));
        return 1;
    }
    let ver_tok = &first.tokens[1];
    match ver_tok.as_word() {
        Some(SUPPORTED_VERSION) => {}
        Some(other) => problems.push(Problem::new(
            ver_tok.line,
            ver_tok.column,
            ProblemKind::UnsupportedVersion {
                found: other.to_owned(),
            },
        )),
        None => problems.push(Problem::new(
            ver_tok.line,
            ver_tok.column,
            ProblemKind::InvalidVersionSyntax,
        )),
    }
    1
}

pub(crate) fn take_single_arg<'a>(
    seen: &mut bool,
    name: &'static str,
    stmt: &'a Statement,
    problems: &mut Vec<Problem>,
    text: Option<TextHeader>,
) -> Option<&'a Token> {
    let head = &stmt.tokens[0];
    if *seen {
        problems.push(Problem::new(
            head.line,
            head.column,
            ProblemKind::DuplicateHeader { name },
        ));
        return None;
    }
    *seen = true;
    if stmt.tokens.len() != 2 {
        let err_tok = stmt.tokens.get(2).unwrap_or(head);
        let arity_error = ProblemKind::InvalidHeaderArity { name };
        let kind = text.map_or(arity_error, TextHeader::syntax_error);
        problems.push(Problem::new(err_tok.line, err_tok.column, kind));
        return None;
    }
    Some(&stmt.tokens[1])
}

pub(crate) fn take_multi_arg<'a>(
    seen: &mut bool,
    name: &'static str,
    stmt: &'a Statement,
    problems: &mut Vec<Problem>,
) -> Option<&'a [Token]> {
    let head = &stmt.tokens[0];
    if *seen {
        problems.push(Problem::new(
            head.line,
            head.column,
            ProblemKind::DuplicateHeader { name },
        ));
        return None;
    }
    *seen = true;
    if stmt.tokens.len() < 2 {
        problems.push(Problem::new(
            head.line,
            head.column,
            ProblemKind::InvalidHeaderArity { name },
        ));
        return None;
    }
    Some(&stmt.tokens[1..])
}

pub(crate) fn push_part_token(
    tok: &Token,
    parts: &mut Vec<PartDecl>,
    seen_names: &mut HashSet<String>,
    pitched_count: &mut usize,
    problems: &mut Vec<Problem>,
) {
    let Some(word) = tok.as_word() else {
        problems.push(Problem::new(
            tok.line,
            tok.column,
            ProblemKind::InvalidPartName {
                found: tok.text_lossy().to_owned(),
            },
        ));
        return;
    };
    let role = match parse_part_name(word) {
        Ok(role) => role,
        Err(kind) => {
            problems.push(Problem::new(tok.line, tok.column, kind));
            return;
        }
    };
    if !seen_names.insert(word.to_owned()) {
        problems.push(Problem::new(
            tok.line,
            tok.column,
            ProblemKind::DuplicatePart {
                name: word.to_owned(),
            },
        ));
        return;
    }
    if role.is_pitched() {
        *pitched_count += 1;
    }
    parts.push(PartDecl {
        name: word.to_owned(),
        role,
    });
}
