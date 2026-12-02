//! Individual header statement parsers and completeness checks.

use std::collections::HashSet;

use crate::headers::description::{TextHeader, check_description_kind};
use crate::headers::{
    MAX_ORDER_LEN, MAX_PITCHED_PARTS, MAX_TEMPO, MIN_TEMPO, OrderEntry, ParsedHeaders, PartDecl,
    SheetKind, TimeSignature, is_header_keyword, is_plain_digits, is_valid_ident, parse_part_name,
    push_part_token, take_multi_arg, take_single_arg,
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
        if word == "section" || stmt.tokens.iter().any(|t| t.kind == TokenKind::Pipe) {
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
            "mst" => problems.push(Problem::new(
                head.line,
                head.column,
                ProblemKind::DuplicateVersion,
            )),
            "title" => self.parse_title(stmt, problems),
            "description" => self.parse_description(stmt, problems),
            "kind" => self.parse_kind(stmt, problems),
            "tags" => self.parse_tags(stmt, problems),
            "tempo" => self.parse_tempo(stmt, problems),
            "time" => self.parse_time(stmt, problems),
            "parts" => self.parse_parts(stmt, problems),
            "order" => self.parse_order(stmt, problems),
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
            "title",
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
        let Some(val) = take_single_arg(&mut self.seen.kind, "kind", stmt, problems, None) else {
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
        let Some(args) = take_multi_arg(&mut self.seen.tags, "tags", stmt, problems) else {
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
        let Some(val) = take_single_arg(&mut self.seen.tempo, "tempo", stmt, problems, None) else {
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
        let Some(val) = take_single_arg(&mut self.seen.time, "time", stmt, problems, None) else {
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
        let Some(args) = take_multi_arg(&mut self.seen.parts, "parts", stmt, problems) else {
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
        let Some(args) = take_multi_arg(&mut self.seen.order, "order", stmt, problems) else {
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
            (self.seen.title, "title"),
            (self.seen.kind, "kind"),
            (self.seen.tags, "tags"),
            (self.seen.tempo, "tempo"),
            (self.seen.parts, "parts"),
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

fn check_time_and_order(
    kind: Option<SheetKind>,
    seen_time: bool,
    seen_order: bool,
    problems: &mut Vec<Problem>,
) {
    match (kind, seen_time, seen_order) {
        (Some(SheetKind::Effect) | None, false, true) => {
            problems.push(Problem::new(1, 1, ProblemKind::OrderWithoutTime));
        }
        (Some(SheetKind::Effect), true, false) => {
            problems.push(Problem::new(
                1,
                1,
                ProblemKind::MissingHeader { name: "order" },
            ));
        }
        (Some(k @ (SheetKind::Music | SheetKind::Win)), false, has_order) => {
            problems.push(Problem::new(
                1,
                1,
                ProblemKind::TimeRequiredForKind { kind: k.as_str() },
            ));
            if !has_order {
                problems.push(Problem::new(
                    1,
                    1,
                    ProblemKind::MissingHeader { name: "order" },
                ));
            }
        }
        (Some(SheetKind::Music | SheetKind::Win) | None, true, false) => {
            problems.push(Problem::new(
                1,
                1,
                ProblemKind::MissingHeader { name: "order" },
            ));
        }
        _ => {}
    }
}

fn parse_time_sig(s: &str) -> Option<TimeSignature> {
    let (num_str, den_str) = s.split_once('/')?;
    if !is_plain_digits(num_str) || !is_plain_digits(den_str) {
        return None;
    }
    let numerator = num_str.parse::<u8>().ok().filter(|&n| n >= 1)?;
    let denominator = den_str
        .parse::<u8>()
        .ok()
        .filter(|&d| matches!(d, 1 | 2 | 4 | 8 | 16 | 32))?;
    Some(TimeSignature {
        numerator,
        denominator,
    })
}
