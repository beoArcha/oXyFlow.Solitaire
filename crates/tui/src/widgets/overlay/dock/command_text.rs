//! Parses the command-line help text into wrapped display rows for the docked window, keeping
//! option descriptions beside their flags when they fit.

use super::super::command_line;
use super::super::how_to_play::content::{Kind, Row};
use super::dock_view::{DETAIL_INDENT, push};
use crate::widgets::text::{pad_right, width as text_width, wrap};

const BASE_INDENT: usize = 2;
const FALLBACK_INDENT: &str = "    ";
const COLUMN_GAP: &str = "  ";
const MIN_DESC_WIDTH: usize = 12;

enum Block {
    Paragraph {
        lead: &'static str,
        text: String,
    },
    Option {
        name: String,
        col: usize,
        desc: String,
    },
}

fn append_text(current: &mut Option<Block>, chunk: &str) {
    let target = match current {
        Some(Block::Paragraph { text, .. } | Block::Option { desc: text, .. }) => text,
        None => return,
    };
    if !target.is_empty() {
        target.push(' ');
    }
    target.push_str(chunk);
}

fn append_paragraph(
    current: &mut Option<Block>,
    rows: &mut Vec<Row>,
    width: usize,
    lead: &'static str,
    chunk: &str,
) {
    if let Some(Block::Paragraph {
        lead: existing,
        text,
    }) = current
        && *existing == lead
    {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(chunk);
        return;
    }
    flush(current, rows, width);
    *current = Some(Block::Paragraph {
        lead,
        text: chunk.to_owned(),
    });
}

fn push_option(rows: &mut Vec<Row>, name: &str, col: usize, desc: &str, width: usize) {
    let desc_width = width.saturating_sub(col);
    let fits_beside = col < width
        && desc_width >= MIN_DESC_WIDTH
        && desc
            .split_whitespace()
            .all(|word| text_width(word) <= desc_width);
    if !fits_beside {
        push(rows, name, width, DETAIL_INDENT, Kind::Body);
        push(rows, desc, width, FALLBACK_INDENT, Kind::Body);
        return;
    }
    let label_width = col.saturating_sub(BASE_INDENT);
    let first_lead = format!("{DETAIL_INDENT}{}", pad_right(name, label_width));
    let lines = wrap(desc, desc_width);
    if lines.is_empty() {
        rows.push(Row {
            lead: first_lead,
            text: String::new(),
            kind: Kind::Body,
        });
        return;
    }
    for (index, line) in lines.into_iter().enumerate() {
        let lead = if index == 0 {
            first_lead.clone()
        } else {
            " ".repeat(col)
        };
        rows.push(Row {
            lead,
            text: line,
            kind: Kind::Body,
        });
    }
}

fn flush(current: &mut Option<Block>, rows: &mut Vec<Row>, width: usize) {
    let Some(block) = current.take() else {
        return;
    };
    match block {
        Block::Paragraph { lead, text } => push(rows, &text, width, lead, Kind::Body),
        Block::Option { name, col, desc } => push_option(rows, &name, col, &desc, width),
    }
}

pub(super) fn body(width: usize) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut current: Option<Block> = None;
    for line in command_line::lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            flush(&mut current, &mut rows, width);
            push(&mut rows, "", width, "", Kind::Body);
            continue;
        }
        let indent = line.chars().take_while(|ch| *ch == ' ').count();
        if indent == 0 {
            if command_line::is_heading(&line) {
                flush(&mut current, &mut rows, width);
                push(&mut rows, trimmed, width, "", Kind::Heading);
            } else {
                append_paragraph(&mut current, &mut rows, width, "", trimmed);
            }
            continue;
        }
        if indent > BASE_INDENT && current.is_some() {
            append_text(&mut current, trimmed);
            continue;
        }
        let rest = line.trim_start();
        if let Some((name, after)) = rest.split_once(COLUMN_GAP) {
            flush(&mut current, &mut rows, width);
            let name = name.trim_end();
            let desc = after.trim();
            let gap = COLUMN_GAP.len() + after.chars().take_while(|ch| *ch == ' ').count();
            let col = indent + text_width(name) + gap;
            current = Some(Block::Option {
                name: name.to_owned(),
                col,
                desc: desc.to_owned(),
            });
        } else {
            append_paragraph(&mut current, &mut rows, width, DETAIL_INDENT, trimmed);
        }
    }
    flush(&mut current, &mut rows, width);
    rows
}
