//! Section, bar and free-cue body parsing for `.mst` sheets.

pub(crate) mod item;
pub(crate) mod resolve;
mod target;
mod timed;

use std::collections::{BTreeMap, HashMap};

use oxysol_music::Role;

use crate::headers::{
    ParsedHeaders, REPEAT_BAR_SYMBOL, SECTION_KEYWORD, SheetKind, TimeSignature, is_header_keyword,
    parse_part_name,
};
use crate::problems::{Problem, ProblemKind};
use crate::tokens::{Statement, Token, TokenKind};
use item::{BarItem, parse_item};
use resolve::{ResolvedEvent, resolve_part_events};

/// A named section with equal-length resolved part tracks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub length_ticks: u32,
    pub tracks: BTreeMap<String, Vec<ResolvedEvent>>,
}

pub(crate) enum ParsedBody {
    Timed(Vec<Section>),
    Free {
        tracks: BTreeMap<String, Vec<ResolvedEvent>>,
        length_ticks: u32,
    },
}

pub(crate) struct PartBars {
    pub first_line: usize,
    pub first_col: usize,
    pub bars: Vec<Vec<BarItem>>,
}

impl PartBars {
    pub fn new(line: usize, col: usize) -> Self {
        Self {
            first_line: line,
            first_col: col,
            bars: Vec::new(),
        }
    }
}

pub(crate) struct SectionBuilder {
    name: String,
    line: usize,
    column: usize,
    part_order: Vec<String>,
    parts: HashMap<String, PartBars>,
}

impl SectionBuilder {
    pub fn new(name: String, line: usize, column: usize) -> Self {
        Self {
            name,
            line,
            column,
            part_order: Vec::new(),
            parts: HashMap::new(),
        }
    }

    pub fn part_mut(&mut self, name: &str, line: usize, col: usize) -> &mut PartBars {
        if !self.parts.contains_key(name) {
            self.part_order.push(name.to_owned());
            self.parts.insert(name.to_owned(), PartBars::new(line, col));
        }
        self.parts
            .entry(name.to_owned())
            .or_insert_with(|| PartBars::new(line, col))
    }

    pub fn finish(self, time: Option<TimeSignature>, problems: &mut Vec<Problem>) -> Section {
        if self.part_order.is_empty() {
            problems.push(Problem::new(
                self.line,
                self.column,
                ProblemKind::EmptySection {
                    name: self.name.clone(),
                },
            ));
            return Section {
                name: self.name,
                length_ticks: 0,
                tracks: BTreeMap::new(),
            };
        }

        let expected_bars = self
            .parts
            .get(&self.part_order[0])
            .map_or(0, |p| p.bars.len());
        let mut tracks = BTreeMap::new();
        let mut max_ticks = 0u32;

        for part_name in &self.part_order {
            let Some(part_bars) = self.parts.get(part_name) else {
                continue;
            };
            if part_bars.bars.len() != expected_bars {
                problems.push(Problem::new(
                    part_bars.first_line,
                    part_bars.first_col,
                    ProblemKind::SectionLengthMismatch {
                        section: self.name.clone(),
                        part: part_name.clone(),
                        bars: part_bars.bars.len(),
                        expected: expected_bars,
                    },
                ));
            }
            let (events, ticks) = resolve_part_events(&part_bars.bars, problems);
            max_ticks = max_ticks.max(ticks);
            tracks.insert(part_name.clone(), events);
        }

        let length_ticks = time
            .and_then(TimeSignature::bar_ticks)
            .and_then(|bar| u32::try_from(expected_bars).ok()?.checked_mul(bar))
            .unwrap_or(max_ticks);

        Section {
            name: self.name,
            length_ticks,
            tracks,
        }
    }
}

pub(crate) fn parse_body(
    statements: &[Statement],
    headers: &ParsedHeaders,
    problems: &mut Vec<Problem>,
) -> ParsedBody {
    let is_free = headers.kind == Some(SheetKind::Effect) && headers.time.is_none();
    let declared: Option<HashMap<&str, Role>> = headers
        .parts
        .as_ref()
        .map(|list| list.iter().map(|p| (p.name.as_str(), p.role)).collect());

    if is_free {
        parse_free_body(
            &statements[headers.body_start..],
            declared.as_ref(),
            problems,
        )
    } else {
        timed::parse_timed_body(
            &statements[headers.body_start..],
            declared.as_ref(),
            headers.time,
            problems,
        )
    }
}

fn parse_free_body(
    statements: &[Statement],
    declared: Option<&HashMap<&str, Role>>,
    problems: &mut Vec<Problem>,
) -> ParsedBody {
    let mut parts: BTreeMap<String, Vec<BarItem>> = BTreeMap::new();
    let mut any_part_line = false;

    for stmt in statements {
        let Some(first) = stmt.tokens.first() else {
            continue;
        };
        if let Some(word) = first.as_word() {
            if is_header_keyword(word) {
                problems.push(Problem::new(
                    first.line,
                    first.column,
                    ProblemKind::HeaderAfterBody {
                        name: word.to_owned(),
                    },
                ));
                continue;
            }
            if word == SECTION_KEYWORD {
                problems.push(Problem::new(
                    first.line,
                    first.column,
                    ProblemKind::SectionWithoutTime,
                ));
                continue;
            }
        }
        any_part_line = true;
        let (part_name, role) = resolve_part_header(first, declared, problems);
        let items = parts.entry(part_name).or_default();
        parse_free_items(&stmt.tokens[1..], role, items, problems);
    }

    if !any_part_line {
        problems.push(Problem::new(1, 1, ProblemKind::EmptyBody));
    }

    let mut tracks = BTreeMap::new();
    let mut length_ticks = 0u32;
    for (part_name, items) in parts {
        let (events, ticks) = resolve_part_events(&[items], problems);
        length_ticks = length_ticks.max(ticks);
        tracks.insert(part_name, events);
    }

    ParsedBody::Free {
        tracks,
        length_ticks,
    }
}

fn parse_free_items(
    tokens: &[Token],
    role: Option<Role>,
    out: &mut Vec<BarItem>,
    problems: &mut Vec<Problem>,
) {
    for tok in tokens {
        if tok.kind == TokenKind::Pipe {
            problems.push(Problem::new(
                tok.line,
                tok.column,
                ProblemKind::BarLineWithoutTime,
            ));
            continue;
        }
        if tok.as_word() == Some(REPEAT_BAR_SYMBOL) {
            problems.push(Problem::new(
                tok.line,
                tok.column,
                ProblemKind::RepeatBarWithoutTime,
            ));
            continue;
        }
        match parse_item(tok, role) {
            Ok(item) => out.push(item),
            Err(problem) => problems.push(problem),
        }
    }
}

pub(crate) fn resolve_part_header(
    tok: &Token,
    declared: Option<&HashMap<&str, Role>>,
    problems: &mut Vec<Problem>,
) -> (String, Option<Role>) {
    let Some(word) = tok.as_word() else {
        problems.push(Problem::new(
            tok.line,
            tok.column,
            ProblemKind::InvalidPartName {
                found: tok.text_lossy().to_owned(),
            },
        ));
        return (tok.text_lossy().to_owned(), None);
    };
    if let Some(&role) = declared.and_then(|map| map.get(word)) {
        return (word.to_owned(), Some(role));
    }
    match parse_part_name(word) {
        Ok(role) => {
            if declared.is_some() {
                problems.push(Problem::new(
                    tok.line,
                    tok.column,
                    ProblemKind::UndeclaredPart {
                        name: word.to_owned(),
                    },
                ));
            }
            (word.to_owned(), Some(role))
        }
        Err(kind) => {
            problems.push(Problem::new(tok.line, tok.column, kind));
            (word.to_owned(), None)
        }
    }
}
