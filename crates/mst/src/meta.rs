//! Source position metadata extracted from parsed `.mst` statements for rule checking.

use std::collections::{BTreeMap, HashMap};

use oxysol_music::Role;

use crate::bars::item::{BarItemKind, parse_item};
use crate::headers::{
    HDR_ORDER, HDR_TAGS, HDR_TEMPO, PartDecl, REPEAT_BAR_SYMBOL, SECTION_KEYWORD,
};
use crate::tokens::{Statement, Token, TokenKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pos {
    pub line: usize,
    pub column: usize,
}

impl Default for Pos {
    fn default() -> Self {
        Self { line: 1, column: 1 }
    }
}

impl Pos {
    pub fn from_token(tok: &Token) -> Self {
        Self {
            line: tok.line,
            column: tok.column,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PitchedNoteRef {
    pub line: usize,
    pub column: usize,
    pub target_text: String,
    pub pitches: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SectionMeta {
    pub name: String,
    pub name_pos: Pos,
    pub part_positions: BTreeMap<String, Pos>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct SheetMeta {
    pub tags_pos: Pos,
    pub tag_positions: Vec<Pos>,
    pub tempo_pos: Pos,
    pub order_pos: Option<Pos>,
    pub order_positions: Vec<Pos>,
    pub sections: Vec<SectionMeta>,
    pub pitched_notes: Vec<PitchedNoteRef>,
}

pub(crate) fn extract_sheet_meta(
    statements: &[Statement],
    body_start: usize,
    parts: &[PartDecl],
    is_timed: bool,
) -> SheetMeta {
    let mut meta = SheetMeta::default();
    let role_map: HashMap<&str, Role> = parts.iter().map(|p| (p.name.as_str(), p.role)).collect();

    extract_header_positions(&statements[..body_start], &mut meta);
    if is_timed {
        extract_timed_positions(&statements[body_start..], &role_map, &mut meta);
    } else {
        extract_free_positions(&statements[body_start..], &role_map, &mut meta);
    }
    meta
}

fn extract_header_positions(headers: &[Statement], meta: &mut SheetMeta) {
    for stmt in headers {
        let Some(head) = stmt.tokens.first() else {
            continue;
        };
        match head.as_word() {
            Some(HDR_TAGS) => {
                meta.tags_pos = Pos::from_token(head);
                meta.tag_positions = stmt.tokens[1..].iter().map(Pos::from_token).collect();
            }
            Some(HDR_TEMPO) => meta.tempo_pos = Pos::from_token(head),
            Some(HDR_ORDER) => {
                meta.order_pos = Some(Pos::from_token(head));
                meta.order_positions = stmt.tokens[1..].iter().map(Pos::from_token).collect();
            }
            _ => {}
        }
    }
}

fn extract_timed_positions(
    body: &[Statement],
    role_map: &HashMap<&str, Role>,
    meta: &mut SheetMeta,
) {
    let mut current: Option<SectionMeta> = None;
    for stmt in body {
        let Some(first) = stmt.tokens.first() else {
            continue;
        };
        if first.as_word() == Some(SECTION_KEYWORD) {
            if let Some(prev) = current.take() {
                meta.sections.push(prev);
            }
            let name_tok = stmt.tokens.get(1).unwrap_or(first);
            current = Some(SectionMeta {
                name: name_tok.text_lossy().to_owned(),
                name_pos: Pos::from_token(name_tok),
                part_positions: BTreeMap::new(),
            });
            continue;
        }
        let Some(part_name) = first.as_word() else {
            continue;
        };
        if let Some(sec) = current.as_mut() {
            sec.part_positions
                .entry(part_name.to_owned())
                .or_insert_with(|| Pos::from_token(first));
        }
        if let Some(&role) = role_map.get(part_name)
            && role.is_pitched()
        {
            collect_pitched_notes(&stmt.tokens[1..], role, &mut meta.pitched_notes);
        }
    }
    if let Some(last) = current {
        meta.sections.push(last);
    }
}

fn extract_free_positions(
    body: &[Statement],
    role_map: &HashMap<&str, Role>,
    meta: &mut SheetMeta,
) {
    for stmt in body {
        let Some(first) = stmt.tokens.first() else {
            continue;
        };
        let Some(part_name) = first.as_word() else {
            continue;
        };
        if let Some(&role) = role_map.get(part_name)
            && role.is_pitched()
        {
            collect_pitched_notes(&stmt.tokens[1..], role, &mut meta.pitched_notes);
        }
    }
}

fn collect_pitched_notes(tokens: &[Token], role: Role, out: &mut Vec<PitchedNoteRef>) {
    for tok in tokens {
        if tok.kind == TokenKind::Pipe || tok.as_word() == Some(REPEAT_BAR_SYMBOL) {
            continue;
        }
        if let Ok(item) = parse_item(tok, Some(role))
            && let BarItemKind::Sound {
                pitches,
                target_text,
                ..
            } = item.kind
        {
            out.push(PitchedNoteRef {
                line: item.line,
                column: item.column,
                target_text,
                pitches,
            });
        }
    }
}
