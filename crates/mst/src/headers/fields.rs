//! The header state: the statement parsers and the final completeness check.

use std::collections::HashSet;

use super::time_order::{check_time_and_order, parse_time_sig};
use crate::headers::description::{TextHeader, check_description_kind};
use crate::headers::{
    HDR_DESCRIPTION, HDR_KIND, HDR_MST, HDR_ORDER, HDR_PARTS, HDR_TAGS, HDR_TEMPO, HDR_TIME,
    HDR_TITLE, MAX_ORDER_LEN, MAX_PITCHED_PARTS, MAX_TEMPO, MIN_TEMPO, OrderEntry, ParsedHeaders,
    PartDecl, SECTION_KEYWORD, SheetKind, TimeSignature, is_header_keyword, is_valid_ident,
    parse_part_name, push_part_token, take_multi_arg, take_single_arg,
};
use crate::problems::{Problem, ProblemKind};
use crate::tokens::{Statement, TokenKind};

#[derive(Default)]
pub(crate) struct HeaderState {
    pub title: Option<String>,
    pub description: Option<String>,
    pub kind: Option<SheetKind>,
    pub tags: Option<Vec<String>>,
    pub tempo: Option<u16>,
    pub time: Option<TimeSignature>,
    pub parts: Option<Vec<PartDecl>>,
    pub order: Option<Vec<OrderEntry>>,
    pub seen: HeaderSeen,
}

#[derive(Default)]
pub(crate) struct HeaderSeen {
    pub title: bool,
    pub description: bool,
    pub kind: bool,
    pub tags: bool,
    pub tempo: bool,
    pub time: bool,
    pub parts: bool,
    pub order: bool,
}

impl HeaderState {
    pub fn has_declared_part(&self, name: &str) -> bool {
        self.parts
            .as_ref()
            .is_some_and(|list| list.iter().any(|p| p.name == name))
    }

    pub fn should_parse_as_header(&self, word: &str, stmt: &Statement) -> bool {
        if is_header_keyword(word) {
            return true;
        }
        if word == SECTION_KEYWORD || stmt.tokens.iter().any(|t| t.kind == TokenKind::Pipe) {
            return false;
        }
        if self.kind == Some(SheetKind::Effect) && self.time.is_none() {
            return false;
        }
        if parse_part_name(word).is_ok() {
            return false;
        }
        !self.has_declared_part(word)
    }

    pub fn handle_statement(&mut self, word: &str, stmt: &Statement, problems: &mut Vec<Problem>) {
        let head = &stmt.tokens[0];
        match word {
            HDR_MST => problems.push(Problem::new(
                head.line,
                head.column,
                ProblemKind::DuplicateVersion,
            )),
            HDR_TITLE => self.parse_title(stmt, problems),
            HDR_DESCRIPTION => self.parse_description(stmt, problems),
            HDR_KIND => self.parse_kind(stmt, problems),
            HDR_TAGS => self.parse_tags(stmt, problems),
            HDR_TEMPO => self.parse_tempo(stmt, problems),
            HDR_TIME => self.parse_time(stmt, problems),
            HDR_PARTS => self.parse_parts(stmt, problems),
            HDR_ORDER => self.parse_order(stmt, problems),
            other => problems.push(Problem::new(
                head.line,
                head.column,
                ProblemKind::UnknownHeader {
                    name: other.to_owned(),
                },
            )),
        }
    }

    fn parse_title(&mut self, stmt: &Statement, problems: &mut Vec<Problem>) {
        let Some(val) = take_single_arg(
            &mut self.seen.title,
            HDR_TITLE,
            stmt,
            problems,
            Some(TextHeader::Title),
        ) else {
            return;
        };
        match &val.kind {
            TokenKind::Quoted(text) => self.title = Some(text.clone()),
            _ => problems.push(Problem::new(
                val.line,
                val.column,
                ProblemKind::InvalidTitleSyntax,
            )),
        }
    }

    fn parse_kind(&mut self, stmt: &Statement, problems: &mut Vec<Problem>) {
        let Some(val) = take_single_arg(&mut self.seen.kind, HDR_KIND, stmt, problems, None) else {
            return;
        };
        if let Some(kind) = val.as_word().and_then(SheetKind::from_str) {
            self.kind = Some(kind);
        } else {
            problems.push(Problem::new(
                val.line,
                val.column,
                ProblemKind::InvalidKind {
                    found: val.text_lossy().to_owned(),
                },
            ));
        }
    }

    fn parse_tags(&mut self, stmt: &Statement, problems: &mut Vec<Problem>) {
        let Some(args) = take_multi_arg(&mut self.seen.tags, HDR_TAGS, stmt, problems) else {
            return;
        };
        let mut tags = Vec::with_capacity(args.len());
        for tok in args {
            if let Some(word) = tok.as_word().filter(|w| is_valid_ident(w)) {
                tags.push(word.to_owned());
            } else {
                problems.push(Problem::new(
                    tok.line,
                    tok.column,
                    ProblemKind::InvalidTag {
                        found: tok.text_lossy().to_owned(),
                    },
                ));
            }
        }
        self.tags = Some(tags);
    }

    fn parse_tempo(&mut self, stmt: &Statement, problems: &mut Vec<Problem>) {
        let Some(val) = take_single_arg(&mut self.seen.tempo, HDR_TEMPO, stmt, problems, None)
        else {
            return;
        };
        let parsed = val
            .as_word()
            .filter(|w| w.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|w| w.parse::<u16>().ok())
            .filter(|bpm| (MIN_TEMPO..=MAX_TEMPO).contains(bpm));
        if let Some(bpm) = parsed {
            self.tempo = Some(bpm);
        } else {
            problems.push(Problem::new(
                val.line,
                val.column,
                ProblemKind::TempoOutOfRange {
                    found: val.text_lossy().to_owned(),
                },
            ));
        }
    }

    fn parse_time(&mut self, stmt: &Statement, problems: &mut Vec<Problem>) {
        let Some(val) = take_single_arg(&mut self.seen.time, HDR_TIME, stmt, problems, None) else {
            return;
        };
        if let Some(ts) = val.as_word().and_then(parse_time_sig) {
            self.time = Some(ts);
        } else {
            problems.push(Problem::new(
                val.line,
                val.column,
                ProblemKind::InvalidTimeSignature {
                    found: val.text_lossy().to_owned(),
                },
            ));
        }
    }

    fn parse_parts(&mut self, stmt: &Statement, problems: &mut Vec<Problem>) {
        let Some(args) = take_multi_arg(&mut self.seen.parts, HDR_PARTS, stmt, problems) else {
            return;
        };
        let mut parts = Vec::with_capacity(args.len());
        let mut seen_names = HashSet::new();
        let mut pitched_count = 0usize;
        for tok in args {
            push_part_token(
                tok,
                &mut parts,
                &mut seen_names,
                &mut pitched_count,
                problems,
            );
        }
        if pitched_count > MAX_PITCHED_PARTS {
            let head = &stmt.tokens[0];
            problems.push(Problem::new(
                head.line,
                head.column,
                ProblemKind::TooManyPitchedParts {
                    count: pitched_count,
                    max: MAX_PITCHED_PARTS,
                },
            ));
        }
        self.parts = Some(parts);
    }

    fn parse_order(&mut self, stmt: &Statement, problems: &mut Vec<Problem>) {
        let Some(args) = take_multi_arg(&mut self.seen.order, HDR_ORDER, stmt, problems) else {
            return;
        };
        if args.len() > MAX_ORDER_LEN {
            let head = &stmt.tokens[0];
            problems.push(Problem::new(
                head.line,
                head.column,
                ProblemKind::OrderTooLong {
                    count: args.len(),
                    max: MAX_ORDER_LEN,
                },
            ));
            self.order = Some(Vec::new());
            return;
        }
        let mut order = Vec::with_capacity(args.len());
        for tok in args {
            if let Some(word) = tok.as_word().filter(|w| is_valid_ident(w)) {
                order.push(OrderEntry {
                    name: word.to_owned(),
                    line: tok.line,
                    column: tok.column,
                });
            } else {
                problems.push(Problem::new(
                    tok.line,
                    tok.column,
                    ProblemKind::InvalidSectionName {
                        found: tok.text_lossy().to_owned(),
                    },
                ));
            }
        }
        self.order = Some(order);
    }

    pub fn finish(self, body_start: usize, problems: &mut Vec<Problem>) -> ParsedHeaders {
        let required = [
            (self.seen.title, HDR_TITLE),
            (self.seen.kind, HDR_KIND),
            (self.seen.tags, HDR_TAGS),
            (self.seen.tempo, HDR_TEMPO),
            (self.seen.parts, HDR_PARTS),
        ];
        for (present, name) in required {
            if !present {
                problems.push(Problem::new(1, 1, ProblemKind::MissingHeader { name }));
            }
        }
        check_time_and_order(self.kind, self.seen.time, self.seen.order, problems);
        check_description_kind(self.kind, self.seen.description, problems);

        ParsedHeaders {
            title: self.title,
            description: self.description,
            kind: self.kind,
            tags: self.tags,
            tempo: self.tempo,
            time: self.time,
            parts: self.parts,
            order: self.order,
            body_start,
        }
    }
}
