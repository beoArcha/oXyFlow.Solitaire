//! Validation rules checked on parsed `.mst` sheets beyond grammar and MIDI limits.

mod sections;
mod tags;

use std::collections::HashSet;

use crate::Sheet;
use crate::headers::SheetKind;
use crate::problems::{Problem, ProblemKind};

const MIN_PLAYABLE_PITCH: u8 = 24;
const MAX_PLAYABLE_PITCH: u8 = 96;

/// Runs all style, tag, pitch, duration and arrangement rules on a parsed [`Sheet`].
pub fn check(sheet: &Sheet) -> Vec<Problem> {
    let mut problems = Vec::new();
    tags::check_tags(sheet, &mut problems);
    check_unused_sections(sheet, &mut problems);
    check_pitched_notes(sheet, &mut problems);
    check_duration(sheet, &mut problems);
    sections::check_kind_rules(sheet, &mut problems);
    problems.sort_by_key(|p| (p.line, p.column));
    problems
}

fn check_unused_sections(sheet: &Sheet, problems: &mut Vec<Problem>) {
    let used: HashSet<&str> = sheet.order.iter().map(String::as_str).collect();
    for sec in &sheet.meta.sections {
        if !used.contains(sec.name.as_str()) {
            problems.push(Problem::new(
                sec.name_pos.line,
                sec.name_pos.column,
                ProblemKind::UnusedSection {
                    name: sec.name.clone(),
                },
            ));
        }
    }
}

fn check_pitched_notes(sheet: &Sheet, problems: &mut Vec<Problem>) {
    for note_ref in &sheet.meta.pitched_notes {
        for (part_text, &pitch) in note_ref.target_text.split('+').zip(note_ref.pitches.iter()) {
            if !(MIN_PLAYABLE_PITCH..=MAX_PLAYABLE_PITCH).contains(&pitch) {
                problems.push(Problem::new(
                    note_ref.line,
                    note_ref.column,
                    ProblemKind::PitchOutOfPlayableRange {
                        note: part_text.to_owned(),
                    },
                ));
            }
        }
    }
}

fn check_duration(sheet: &Sheet, problems: &mut Vec<Problem>) {
    let total_ticks = u64::from(sheet.total_ticks());
    let tps = 8 * u64::from(sheet.tempo);
    let (min_secs, max_secs) = match sheet.kind {
        SheetKind::Music => (60u64, 120u64),
        SheetKind::Win => (8u64, 15u64),
        SheetKind::Effect => (0u64, 1u64),
    };
    if total_ticks < min_secs * tps || total_ticks > max_secs * tps {
        problems.push(Problem::new(
            sheet.meta.tempo_pos.line,
            sheet.meta.tempo_pos.column,
            ProblemKind::DurationOutOfRange {
                kind: sheet.kind.as_str(),
                actual_ticks: sheet.total_ticks(),
                tempo: sheet.tempo,
                min_seconds: min_secs as u32,
                max_seconds: max_secs as u32,
            },
        ));
    }
}
