//! Validation rules checked on parsed `.mst` sheets beyond grammar and MIDI limits.

mod sections;
pub(crate) mod tags;

use std::collections::HashSet;

use crate::Sheet;
use crate::headers::SheetKind;
use crate::problems::{Problem, ProblemKind};
use crate::timing::ticks_per_second;

/// MIDI key of C1.
const MIN_PLAYABLE_PITCH: u8 = 24;
/// MIDI key of C7.
const MAX_PLAYABLE_PITCH: u8 = 96;
/// Allowed `(min, max)` duration in seconds for `music` sheets.
const MUSIC_SECONDS: (u32, u32) = (60, 120);
/// Allowed `(min, max)` duration in seconds for `win` sheets.
const WIN_SECONDS: (u32, u32) = (8, 15);
/// Allowed `(min, max)` duration in seconds for `effect` sheets.
const EFFECT_SECONDS: (u32, u32) = (0, 1);

/// The rules of `docs/tech/architecture/mst.md` that [`crate::parse`] does not enforce, sorted by position.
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
    let per_second = ticks_per_second(sheet.tempo);
    let (min_seconds, max_seconds) = match sheet.kind {
        SheetKind::Music => MUSIC_SECONDS,
        SheetKind::Win => WIN_SECONDS,
        SheetKind::Effect => EFFECT_SECONDS,
    };
    let allowed = u64::from(min_seconds) * per_second..=u64::from(max_seconds) * per_second;
    if !allowed.contains(&total_ticks) {
        problems.push(Problem::new(
            sheet.meta.tempo_pos.line,
            sheet.meta.tempo_pos.column,
            ProblemKind::DurationOutOfRange {
                kind: sheet.kind.as_str(),
                actual_ticks: sheet.total_ticks(),
                tempo: sheet.tempo,
                min_seconds,
                max_seconds,
            },
        ));
    }
}
