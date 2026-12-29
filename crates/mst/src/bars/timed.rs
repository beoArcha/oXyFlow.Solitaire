//! Timed section and bar parsing for `.mst` sheets.

use std::collections::{HashMap, HashSet};

use oxysol_music::Role;

use crate::bars::item::parse_item;
use crate::bars::{ParsedBody, PartBars, SectionBuilder, resolve_part_header};
use crate::headers::{
    REPEAT_BAR_SYMBOL, SECTION_KEYWORD, TimeSignature, is_header_keyword, is_valid_ident,
};
use crate::problems::{Problem, ProblemKind};
use crate::tokens::{Statement, Token, TokenKind};

pub(crate) fn parse_timed_body(
    statements: &[Statement],
    declared: Option<&HashMap<&str, Role>>,
    time: Option<TimeSignature>,
    problems: &mut Vec<Problem>,
) -> ParsedBody {
    let mut sections = Vec::new();
    let mut seen_sections = HashSet::new();
    let mut current: Option<SectionBuilder> = None;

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
                if let Some(prev) = current.take() {
                    sections.push(prev.finish(time, problems));
                }
                current = Some(start_section(stmt, &mut seen_sections, problems));
                continue;
            }
        }
        parse_timed_part_line(stmt, &mut current, declared, time, problems);
    }

    if let Some(prev) = current {
        sections.push(prev.finish(time, problems));
    }
    if sections.is_empty() {
        problems.push(Problem::new(1, 1, ProblemKind::EmptyBody));
    }

    ParsedBody::Timed(sections)
}

fn start_section(
    stmt: &Statement,
    seen: &mut HashSet<String>,
    problems: &mut Vec<Problem>,
) -> SectionBuilder {
    let head = &stmt.tokens[0];
    if stmt.tokens.len() != 2 {
        problems.push(Problem::new(
            head.line,
            head.column,
            ProblemKind::InvalidSectionSyntax,
        ));
        return SectionBuilder::new(String::new(), head.line, head.column);
    }
    let name_tok = &stmt.tokens[1];
    let Some(name) = name_tok.as_word().filter(|w| is_valid_ident(w)) else {
        problems.push(Problem::new(
            name_tok.line,
            name_tok.column,
            ProblemKind::InvalidSectionName {
                found: name_tok.text_lossy().to_owned(),
            },
        ));
        return SectionBuilder::new(String::new(), head.line, head.column);
    };
    if !seen.insert(name.to_owned()) {
        problems.push(Problem::new(
            name_tok.line,
            name_tok.column,
            ProblemKind::DuplicateSection {
                name: name.to_owned(),
            },
        ));
    }
    SectionBuilder::new(name.to_owned(), head.line, head.column)
}

fn parse_timed_part_line(
    stmt: &Statement,
    current: &mut Option<SectionBuilder>,
    declared: Option<&HashMap<&str, Role>>,
    time: Option<TimeSignature>,
    problems: &mut Vec<Problem>,
) {
    let first = &stmt.tokens[0];
    if current.is_none() {
        problems.push(Problem::new(
            first.line,
            first.column,
            ProblemKind::PartLineOutsideSection,
        ));
    }
    let (part_name, role) = resolve_part_header(first, declared, problems);
    let rest = &stmt.tokens[1..];
    let Some(bar_slices) = split_bar_slices(first, rest, problems) else {
        return;
    };

    let mut fallback;
    let part_bars = match current.as_mut() {
        Some(sec) => sec.part_mut(&part_name, first.line, first.column),
        None => {
            fallback = PartBars::new(first.line, first.column);
            &mut fallback
        }
    };

    for (pipe_tok, slice) in bar_slices {
        let bar_num = part_bars.bars.len() + 1;
        parse_single_bar(
            &part_name, role, bar_num, pipe_tok, slice, time, part_bars, problems,
        );
    }
}

fn split_bar_slices<'a>(
    first: &Token,
    rest: &'a [Token],
    problems: &mut Vec<Problem>,
) -> Option<Vec<(&'a Token, &'a [Token])>> {
    let pipe_indices: Vec<usize> = rest
        .iter()
        .enumerate()
        .filter_map(|(i, t)| (t.kind == TokenKind::Pipe).then_some(i))
        .collect();
    if pipe_indices.len() < 2 {
        let col = rest.first().map_or(first.column, |t| t.column);
        let kind = if pipe_indices.is_empty() {
            ProblemKind::MissingBarLines
        } else {
            ProblemKind::UnclosedBar
        };
        problems.push(Problem::new(first.line, col, kind));
        return None;
    }
    if pipe_indices[0] != 0 {
        let tok = &rest[0];
        problems.push(Problem::new(
            tok.line,
            tok.column,
            ProblemKind::MissingBarLines,
        ));
    }
    if pipe_indices[pipe_indices.len() - 1] != rest.len() - 1 {
        let last = &rest[rest.len() - 1];
        problems.push(Problem::new(
            last.line,
            last.column,
            ProblemKind::UnclosedBar,
        ));
    }

    let mut slices = Vec::with_capacity(pipe_indices.len() - 1);
    for pair in pipe_indices.windows(2) {
        slices.push((&rest[pair[0]], &rest[pair[0] + 1..pair[1]]));
    }
    Some(slices)
}

#[allow(
    clippy::too_many_arguments,
    reason = "bar parser tracks part context and error recovery state"
)]
fn parse_single_bar(
    part_name: &str,
    role: Option<Role>,
    bar_num: usize,
    pipe_tok: &Token,
    slice: &[Token],
    time: Option<TimeSignature>,
    part_bars: &mut PartBars,
    problems: &mut Vec<Problem>,
) {
    if slice.is_empty() {
        problems.push(Problem::new(
            pipe_tok.line,
            pipe_tok.column,
            ProblemKind::EmptyBar {
                bar: bar_num,
                part: part_name.to_owned(),
            },
        ));
        part_bars.bars.push(Vec::new());
        return;
    }
    if let Some(pct_tok) = slice
        .iter()
        .find(|t| t.as_word() == Some(REPEAT_BAR_SYMBOL))
    {
        if slice.len() > 1 {
            problems.push(Problem::new(
                pct_tok.line,
                pct_tok.column,
                ProblemKind::RepeatBarWithItems {
                    bar: bar_num,
                    part: part_name.to_owned(),
                },
            ));
            part_bars.bars.push(Vec::new());
        } else if let Some(prev) = part_bars.bars.last() {
            part_bars.bars.push(prev.clone());
        } else {
            problems.push(Problem::new(
                pct_tok.line,
                pct_tok.column,
                ProblemKind::RepeatBarWithoutPrevious {
                    bar: bar_num,
                    part: part_name.to_owned(),
                },
            ));
            part_bars.bars.push(Vec::new());
        }
        return;
    }

    let mut items = Vec::with_capacity(slice.len());
    let mut bar_ticks = 0u32;
    let mut had_error = false;
    for tok in slice {
        match parse_item(tok, role) {
            Ok(item) => {
                match item.total_ticks().and_then(|t| bar_ticks.checked_add(t)) {
                    Some(sum) => bar_ticks = sum,
                    None => {
                        problems.push(Problem::new(
                            tok.line,
                            tok.column,
                            ProblemKind::DurationOverflow,
                        ));
                        had_error = true;
                    }
                }
                items.push(item);
            }
            Err(problem) => {
                problems.push(problem);
                had_error = true;
            }
        }
    }

    if !had_error
        && let Some(ts) = time
        && let Some(expected_ticks) = ts.bar_ticks()
        && bar_ticks != expected_ticks
    {
        let anchor = &slice[0];
        problems.push(Problem::new(
            anchor.line,
            anchor.column,
            ProblemKind::BarDurationMismatch {
                bar: bar_num,
                part: part_name.to_owned(),
                actual_ticks: bar_ticks,
                numerator: ts.numerator,
                denominator: ts.denominator,
            },
        ));
    }

    part_bars.bars.push(items);
}
