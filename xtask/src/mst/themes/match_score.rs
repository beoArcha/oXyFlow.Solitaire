//! Melody extraction from `.mst` sheets and weighted semi-global alignment against a theme.

use std::collections::BTreeSet;

use oxysol_mst::{Sheet, TICKS_PER_QUARTER, TimeSignature};

use super::abc::ThemeNote;

/// Minimum normalized alignment score (`0.0..=1.0`) for a theme to count as present in a sheet.
pub(super) const THEME_MATCH_MIN_SCORE: f64 = 0.60;

const MATCH_PITCH_SCORE: f64 = 1.0;
const RHYTHM_BONUS_MAX: f64 = 0.20;
const MAX_RHYTHM_LOG_DIFF: f64 = 1.0;
const MISMATCH_PENALTY: f64 = 0.50;
const SKIP_SHEET_PENALTY: f64 = 0.65;
const SKIP_THEME_PENALTY: f64 = 0.65;
const GRACE_NOTE_RATIO: f64 = 0.50;
const MAX_SILENCE_GAP_BEATS: f64 = 8.0;
const MAX_SHIFT_SEED_NOTES: usize = 2;

/// Best alignment found across all melodic parts of a sheet.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct MatchResult {
    pub score: f64,
    pub section: String,
    pub bar: usize,
    pub part: String,
}

#[derive(Debug, Clone)]
struct MelodyNote {
    pitch: u8,
    beats: f64,
    section: String,
    bar: usize,
}

#[derive(Debug, Clone, Copy)]
struct DpCell {
    score: f64,
    start_idx: usize,
}

/// Searches every pitched part of `sheet` in playback order and returns the best theme alignment.
pub(super) fn best_match(sheet: &Sheet, theme_notes: &[ThemeNote]) -> Option<MatchResult> {
    let theme = collapse_theme_repeats(theme_notes);
    if theme.is_empty() {
        return None;
    }
    let theme_median = median_beats(theme.iter().map(|n| n.beats));
    let bar_ticks = sheet.time.and_then(TimeSignature::bar_ticks);

    let mut best: Option<MatchResult> = None;
    for part in &sheet.parts {
        if !part.role.is_pitched() {
            continue;
        }
        let part_median = part_median_beats(sheet, &part.name);
        for phrase in extract_part_phrases(sheet, &part.name, bar_ticks) {
            if phrase.is_empty() {
                continue;
            }
            let candidate = match_phrase(&part.name, &phrase, &theme, theme_median, part_median);
            if best.as_ref().is_none_or(|cur| candidate.score > cur.score) {
                best = Some(candidate);
            }
        }
    }
    best
}

fn collapse_theme_repeats(notes: &[ThemeNote]) -> Vec<ThemeNote> {
    let mut collapsed: Vec<ThemeNote> = Vec::with_capacity(notes.len());
    for &note in notes {
        if let Some(last) = collapsed.last_mut().filter(|last| last.pitch == note.pitch) {
            last.beats += note.beats;
        } else {
            collapsed.push(note);
        }
    }
    collapsed
}

fn part_median_beats(sheet: &Sheet, part_name: &str) -> f64 {
    let beats = sheet
        .order
        .iter()
        .filter_map(|name| sheet.section(name))
        .flat_map(|section| {
            section
                .tracks
                .get(part_name)
                .into_iter()
                .flatten()
                .filter(|event| !event.pitches.is_empty())
                .map(|event| f64::from(event.duration_ticks) / f64::from(TICKS_PER_QUARTER))
        });
    median_beats(beats)
}

fn extract_part_phrases(
    sheet: &Sheet,
    part_name: &str,
    bar_ticks: Option<u32>,
) -> Vec<Vec<MelodyNote>> {
    let mut phrases: Vec<Vec<MelodyNote>> = Vec::new();
    let mut current: Vec<MelodyNote> = Vec::new();
    let mut section_offset = 0u64;
    let mut last_end_abs: Option<u64> = None;
    let max_gap_ticks = (MAX_SILENCE_GAP_BEATS * f64::from(TICKS_PER_QUARTER)) as u64;

    for section_name in &sheet.order {
        let Some(section) = sheet.section(section_name) else {
            continue;
        };
        if let Some(events) = section.tracks.get(part_name) {
            let mut prev_end_local: Option<u32> = None;
            for event in events {
                let Some(&pitch) = event.pitches.iter().max() else {
                    continue;
                };
                let abs_start = section_offset + u64::from(event.start_tick);
                if last_end_abs.is_some_and(|end| abs_start.saturating_sub(end) >= max_gap_ticks)
                    && !current.is_empty()
                {
                    phrases.push(std::mem::take(&mut current));
                }
                let beats = f64::from(event.duration_ticks) / f64::from(TICKS_PER_QUARTER);
                let bar = bar_ticks.map_or(1, |bt| (event.start_tick / bt) as usize + 1);
                let contiguous = prev_end_local == Some(event.start_tick);
                if contiguous
                    && let Some(last) = current
                        .last_mut()
                        .filter(|last| last.pitch == pitch && last.section == *section_name)
                {
                    last.beats += beats;
                } else {
                    current.push(MelodyNote {
                        pitch,
                        beats,
                        section: section_name.clone(),
                        bar,
                    });
                }
                let local_end = event.start_tick.saturating_add(event.duration_ticks);
                prev_end_local = Some(local_end);
                last_end_abs = Some(section_offset + u64::from(local_end));
            }
        }
        section_offset = section_offset.saturating_add(u64::from(section.length_ticks));
    }
    if !current.is_empty() {
        phrases.push(current);
    }
    phrases
}

/// Aligns the theme against one melodic phrase across candidate transpositions so key, octave and
/// tempo cancel out. Short extra sheet notes (grace notes) pay only a fraction of the skip penalty
/// scaled by their length relative to the part's median note duration.
fn match_phrase(
    part_name: &str,
    stream: &[MelodyNote],
    theme: &[ThemeNote],
    theme_median: f64,
    stream_median: f64,
) -> MatchResult {
    let shifts = candidate_transpositions(stream, theme);
    let max_possible = theme.len() as f64 * (MATCH_PITCH_SCORE + RHYTHM_BONUS_MAX);

    let mut best_cell = DpCell {
        score: f64::NEG_INFINITY,
        start_idx: 0,
    };
    for shift in shifts {
        let cell = align_with_shift(stream, theme, shift, stream_median, theme_median);
        if cell.score > best_cell.score {
            best_cell = cell;
        }
    }

    let normalized = (best_cell.score / max_possible).clamp(0.0, 1.0);
    let origin = &stream[best_cell.start_idx.min(stream.len() - 1)];
    MatchResult {
        score: normalized,
        section: origin.section.clone(),
        bar: origin.bar,
        part: part_name.to_owned(),
    }
}

fn candidate_transpositions(stream: &[MelodyNote], theme: &[ThemeNote]) -> BTreeSet<i16> {
    let mut shifts = BTreeSet::new();
    for theme_note in theme.iter().take(MAX_SHIFT_SEED_NOTES) {
        for sheet_note in stream {
            shifts.insert(i16::from(sheet_note.pitch) - i16::from(theme_note.pitch));
        }
    }
    shifts
}

fn align_with_shift(
    stream: &[MelodyNote],
    theme: &[ThemeNote],
    shift: i16,
    stream_median: f64,
    theme_median: f64,
) -> DpCell {
    let cols = stream.len() + 1;
    let mut prev: Vec<DpCell> = (0..cols)
        .map(|j| DpCell {
            score: 0.0,
            start_idx: j,
        })
        .collect();
    let mut curr = vec![
        DpCell {
            score: 0.0,
            start_idx: 0
        };
        cols
    ];

    for (i, theme_note) in theme.iter().enumerate() {
        let target_pitch = i16::from(theme_note.pitch) + shift;
        curr[0] = DpCell {
            score: prev[0].score - SKIP_THEME_PENALTY,
            start_idx: prev[0].start_idx,
        };
        for j in 1..cols {
            let sheet_note = &stream[j - 1];
            let diag = diagonal_step(
                prev[j - 1],
                target_pitch,
                theme_note.beats,
                sheet_note,
                theme_median,
                stream_median,
            );
            let prev_sheet_note = (j >= 2).then(|| &stream[j - 2]);
            let skip_sheet = skip_sheet_step(
                curr[j - 1],
                target_pitch,
                sheet_note,
                prev_sheet_note,
                stream_median,
            );
            let skip_theme = DpCell {
                score: prev[j].score - SKIP_THEME_PENALTY,
                start_idx: prev[j].start_idx,
            };
            curr[j] = best_of_three(diag, skip_sheet, skip_theme);
        }
        std::mem::swap(&mut prev, &mut curr);
        let _ = i;
    }

    prev.into_iter()
        .skip(1)
        .max_by(|a, b| a.score.total_cmp(&b.score))
        .unwrap_or(DpCell {
            score: 0.0,
            start_idx: 0,
        })
}

fn diagonal_step(
    from: DpCell,
    target_pitch: i16,
    theme_beats: f64,
    sheet_note: &MelodyNote,
    theme_median: f64,
    stream_median: f64,
) -> DpCell {
    let delta = if i16::from(sheet_note.pitch) == target_pitch {
        MATCH_PITCH_SCORE + rhythm_bonus(theme_beats, sheet_note.beats, theme_median, stream_median)
    } else {
        -MISMATCH_PENALTY
    };
    DpCell {
        score: from.score + delta,
        start_idx: from.start_idx,
    }
}

fn skip_sheet_step(
    from: DpCell,
    target_pitch: i16,
    sheet_note: &MelodyNote,
    prev_sheet_note: Option<&MelodyNote>,
    stream_median: f64,
) -> DpCell {
    let after_grace =
        prev_sheet_note.is_some_and(|prev| prev.beats < stream_median * GRACE_NOTE_RATIO);
    let penalty = if i16::from(sheet_note.pitch) == target_pitch && after_grace {
        0.0
    } else {
        let weight = (sheet_note.beats / stream_median).min(1.0);
        SKIP_SHEET_PENALTY * weight
    };
    DpCell {
        score: from.score - penalty,
        start_idx: from.start_idx,
    }
}

fn best_of_three(a: DpCell, b: DpCell, c: DpCell) -> DpCell {
    let ab = if b.score > a.score { b } else { a };
    if c.score > ab.score { c } else { ab }
}

fn rhythm_bonus(theme_beats: f64, sheet_beats: f64, theme_median: f64, stream_median: f64) -> f64 {
    if theme_beats <= 0.0 || sheet_beats <= 0.0 || theme_median <= 0.0 || stream_median <= 0.0 {
        return 0.0;
    }
    let log_diff =
        ((sheet_beats / stream_median).log2() - (theme_beats / theme_median).log2()).abs();
    RHYTHM_BONUS_MAX * (1.0 - log_diff / MAX_RHYTHM_LOG_DIFF).max(0.0)
}

fn median_beats(values: impl Iterator<Item = f64>) -> f64 {
    let mut sorted: Vec<f64> = values.filter(|v| *v > 0.0).collect();
    if sorted.is_empty() {
        return 1.0;
    }
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        0.5 * (sorted[mid - 1] + sorted[mid])
    } else {
        sorted[mid]
    }
}
