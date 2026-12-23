//! Pure parser, formatter, rule checker and MIDI compiler for `.mst` (music sheet text) version 1.
//!
//! Does no file, terminal, clock or network access.

mod bars;
mod compile;
mod format;
mod headers;
mod meta;
mod problems;
mod rules;
mod timing;
mod tokens;

use std::collections::{BTreeMap, HashMap};

pub use bars::Section;
pub use bars::resolve::ResolvedEvent;
pub use compile::compile;
pub use format::format;
pub use headers::{
    MAX_ORDER_LEN, MAX_PITCHED_PARTS, MAX_TEMPO, MIN_TEMPO, PartDecl, SheetKind, TimeSignature,
};
pub use problems::{Problem, ProblemKind};
pub use rules::check;
pub use timing::TICKS_PER_QUARTER;

use bars::ParsedBody;
use headers::parse_headers;
use meta::{SheetMeta, extract_sheet_meta};
use tokens::tokenize;

/// Maximum total MIDI ticks compiled from a single sheet (well within MIDI `u28` delta limits).
pub const MAX_TOTAL_TICKS: u32 = 10_000_000;

/// A validated `.mst` sheet ready to compile to MIDI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub title: String,
    pub description: Option<String>,
    pub kind: SheetKind,
    pub tags: Vec<String>,
    pub tempo: u16,
    pub time: Option<TimeSignature>,
    pub parts: Vec<PartDecl>,
    pub order: Vec<String>,
    pub sections: Vec<Section>,
    pub free_tracks: BTreeMap<String, Vec<ResolvedEvent>>,
    free_length_ticks: u32,
    pub(crate) meta: SheetMeta,
}

impl Sheet {
    /// Looks up a named section by its name.
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name == name)
    }

    /// Total length of the compiled sequence in MIDI ticks (480 ticks per quarter note).
    pub fn total_ticks(&self) -> u32 {
        if self.time.is_some() {
            self.order
                .iter()
                .filter_map(|name| self.section(name))
                .fold(0u32, |acc, sec| acc.saturating_add(sec.length_ticks))
        } else {
            self.free_length_ticks
        }
    }
}

/// Parses `.mst` sheet text, collecting every problem found rather than stopping at the first.
pub fn parse(text: &str) -> Result<Sheet, Vec<Problem>> {
    let statements = tokenize(text);
    let mut problems = Vec::new();
    let headers = parse_headers(&statements, &mut problems);
    let body = bars::parse_body(&statements, &headers, &mut problems);

    let (sections, free_tracks, free_length_ticks) = match body {
        ParsedBody::Timed(sections) => (sections, BTreeMap::new(), 0),
        ParsedBody::Free {
            tracks,
            length_ticks,
        } => (Vec::new(), tracks, length_ticks),
    };

    let section_ticks: HashMap<&str, u32> = sections
        .iter()
        .map(|sec| (sec.name.as_str(), sec.length_ticks))
        .collect();

    let mut order_names = Vec::new();
    let mut total_ticks = free_length_ticks;
    if let Some(entries) = headers.order {
        let mut overflowed = false;
        for entry in entries {
            match section_ticks.get(entry.name.as_str()) {
                Some(&len) => match total_ticks.checked_add(len) {
                    Some(sum) if sum <= MAX_TOTAL_TICKS => total_ticks = sum,
                    _ if !overflowed => {
                        overflowed = true;
                        problems.push(Problem::new(
                            entry.line,
                            entry.column,
                            ProblemKind::DurationOverflow,
                        ));
                    }
                    _ => {}
                },
                None => problems.push(Problem::new(
                    entry.line,
                    entry.column,
                    ProblemKind::UnknownSectionInOrder {
                        name: entry.name.clone(),
                    },
                )),
            }
            order_names.push(entry.name);
        }
    }

    if !problems.is_empty() {
        problems.sort_by_key(|p| (p.line, p.column));
        return Err(problems);
    }

    let (Some(title), Some(kind), Some(tags), Some(tempo), Some(parts)) = (
        headers.title,
        headers.kind,
        headers.tags,
        headers.tempo,
        headers.parts,
    ) else {
        return Err(problems);
    };

    let meta = extract_sheet_meta(
        &statements,
        headers.body_start,
        &parts,
        headers.time.is_some(),
    );

    Ok(Sheet {
        title,
        description: headers.description,
        kind,
        tags,
        tempo,
        time: headers.time,
        parts,
        order: order_names,
        sections,
        free_tracks,
        free_length_ticks,
        meta,
    })
}

#[cfg(test)]
mod tests;
