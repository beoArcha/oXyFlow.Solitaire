//! Section and bar timeline of a timed `.mst` sheet (`cargo xtask mst timeline`).

use std::fs;
use std::path::Path;

use oxysol_mst::{PartDecl, ResolvedEvent, Section, Sheet, TICKS_PER_QUARTER, TimeSignature};
use serde::{Deserialize, Serialize};

use super::error::{Diagnostic, MstError};
use super::scan::{MST_EXTENSION, audio_dir, display_rel, manifest_path};

const MICROSECONDS_PER_MINUTE: u64 = 60_000_000;
const MICROS_PER_MILLISECOND: u128 = 1_000;

/// Time signature serialized in the JSON timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(super) struct TimelineTime {
    pub numerator: u8,
    pub denominator: u8,
}

/// One bar on the piece timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct TimelineBar {
    pub bar: usize,
    pub section_bar: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub beats: u8,
    pub parts: Vec<String>,
}

/// One section occurrence in playback order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct TimelineSection {
    pub name: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub bars: Vec<TimelineBar>,
}

/// Full timeline of a timed piece in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct PieceTimeline {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub tempo: u16,
    pub time: TimelineTime,
    pub length_ms: u64,
    pub bar_count: usize,
    pub sections: Vec<TimelineSection>,
}

#[derive(Debug, Deserialize)]
struct RawManifest {
    sound: Vec<RawSound>,
}

#[derive(Debug, Deserialize)]
struct RawSound {
    id: String,
    file: String,
}

/// Computes the timeline for manifest entry `id` under `root`.
pub(super) fn timeline_for_id(root: &Path, id: &str) -> Result<PieceTimeline, MstError> {
    let manifest_file = manifest_path(root);
    let manifest_text = fs::read_to_string(&manifest_file).map_err(|source| MstError::Io {
        path: manifest_file.clone(),
        source,
    })?;
    let manifest: RawManifest =
        toml::from_str(&manifest_text).map_err(|source| MstError::Manifest {
            path: manifest_file,
            source: Box::new(source),
        })?;
    let Some(entry) = manifest.sound.iter().find(|sound| sound.id == id) else {
        return Err(MstError::UnknownPiece {
            id: id.to_owned(),
            available: unique_ids(&manifest.sound),
        });
    };
    let sheet_path = audio_dir(root)
        .join(&entry.file)
        .with_extension(MST_EXTENSION);
    let text = fs::read_to_string(&sheet_path).map_err(|source| MstError::Io {
        path: sheet_path.clone(),
        source,
    })?;
    let sheet = oxysol_mst::parse(&text).map_err(|problems| {
        let rel = display_rel(root, &sheet_path);
        for problem in &problems {
            eprintln!(
                "{}",
                Diagnostic::new(
                    rel.clone(),
                    problem.line,
                    problem.column,
                    problem.kind.to_string(),
                )
            );
        }
        MstError::Failed {
            count: problems.len(),
        }
    })?;
    build_timeline(id, &sheet)
}

/// Computes the section-and-bar timeline of a parsed timed sheet.
pub(super) fn build_timeline(id: &str, sheet: &Sheet) -> Result<PieceTimeline, MstError> {
    let Some(time) = sheet.time else {
        return Err(MstError::NoTimeline { id: id.to_owned() });
    };
    let Some(bar_ticks) = time.bar_ticks().filter(|&ticks| ticks > 0) else {
        return Err(MstError::NoTimeline { id: id.to_owned() });
    };
    let tempo_micros = MICROSECONDS_PER_MINUTE / u64::from(sheet.tempo);
    let mut section_base = 0u64;
    let mut global_bar = 0usize;
    let mut sections = Vec::with_capacity(sheet.order.len());

    for name in &sheet.order {
        let Some(section) = sheet.section(name) else {
            continue;
        };
        let built = build_section(
            section,
            &sheet.parts,
            time,
            bar_ticks,
            tempo_micros,
            section_base,
            &mut global_bar,
        );
        section_base = section_base.saturating_add(u64::from(section.length_ticks));
        sections.push(built);
    }

    let length_ms = tick_to_ms(u64::from(sheet.total_ticks()), tempo_micros);
    Ok(PieceTimeline {
        id: id.to_owned(),
        title: sheet.title.clone(),
        kind: sheet.kind.as_str().to_owned(),
        tempo: sheet.tempo,
        time: TimelineTime {
            numerator: time.numerator,
            denominator: time.denominator,
        },
        length_ms,
        bar_count: global_bar,
        sections,
    })
}

fn build_section(
    section: &Section,
    parts: &[PartDecl],
    time: TimeSignature,
    bar_ticks: u32,
    tempo_micros: u64,
    section_base: u64,
    global_bar: &mut usize,
) -> TimelineSection {
    let bar_count = section.length_ticks / bar_ticks;
    let mut bars = Vec::with_capacity(bar_count as usize);
    for idx in 0..bar_count {
        *global_bar += 1;
        let local_start = idx.saturating_mul(bar_ticks);
        let local_end = local_start.saturating_add(bar_ticks);
        let abs_start = section_base.saturating_add(u64::from(local_start));
        let abs_end = section_base.saturating_add(u64::from(local_end));
        bars.push(TimelineBar {
            bar: *global_bar,
            section_bar: (idx + 1) as usize,
            start_ms: tick_to_ms(abs_start, tempo_micros),
            end_ms: tick_to_ms(abs_end, tempo_micros),
            beats: time.numerator,
            parts: active_parts(section, parts, local_start, local_end),
        });
    }
    let start_ms = tick_to_ms(section_base, tempo_micros);
    let end_ms = tick_to_ms(
        section_base.saturating_add(u64::from(section.length_ticks)),
        tempo_micros,
    );
    TimelineSection {
        name: section.name.clone(),
        start_ms,
        end_ms,
        bars,
    }
}

fn active_parts(
    section: &Section,
    parts: &[PartDecl],
    bar_start: u32,
    bar_end: u32,
) -> Vec<String> {
    parts
        .iter()
        .filter(|part| {
            section
                .tracks
                .get(&part.name)
                .is_some_and(|events| overlaps_bar(events, bar_start, bar_end))
        })
        .map(|part| part.name.clone())
        .collect()
}

fn overlaps_bar(events: &[ResolvedEvent], bar_start: u32, bar_end: u32) -> bool {
    events.iter().any(|ev| {
        ev.duration_ticks > 0
            && ev.start_tick < bar_end
            && ev.start_tick.saturating_add(ev.duration_ticks) > bar_start
    })
}

/// Converts MIDI ticks to milliseconds using the integer tempo written into the compiled SMF.
fn tick_to_ms(tick: u64, tempo_micros: u64) -> u64 {
    let divisor = u128::from(TICKS_PER_QUARTER) * MICROS_PER_MILLISECOND;
    let elapsed = u128::from(tick) * u128::from(tempo_micros);
    let ms = (elapsed + divisor / 2) / divisor;
    u64::try_from(ms).unwrap_or(u64::MAX)
}

fn unique_ids(sounds: &[RawSound]) -> Vec<String> {
    let mut ids = Vec::new();
    for sound in sounds {
        if !ids.contains(&sound.id) {
            ids.push(sound.id.clone());
        }
    }
    ids
}

/// Formats `timeline` as a human-readable aligned table.
pub(super) fn format_table(timeline: &PieceTimeline) -> String {
    let mut lines = vec![
        format!(
            "{}: {} ({}, {} BPM, {}/{}, {} ms)",
            timeline.id,
            timeline.title,
            timeline.kind,
            timeline.tempo,
            timeline.time.numerator,
            timeline.time.denominator,
            timeline.length_ms,
        ),
        String::new(),
        format!(
            "{:<10} {:>4} {:>7} {:>8} {:>8} {:>5}  parts",
            "section", "bar", "sec_bar", "start_ms", "end_ms", "beats"
        ),
    ];
    for section in &timeline.sections {
        for bar in &section.bars {
            let parts = if bar.parts.is_empty() {
                "-".to_owned()
            } else {
                bar.parts.join(", ")
            };
            lines.push(format!(
                "{:<10} {:>4} {:>7} {:>8} {:>8} {:>5}  {}",
                section.name, bar.bar, bar.section_bar, bar.start_ms, bar.end_ms, bar.beats, parts
            ));
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Serializes `timeline` as pretty JSON.
pub(super) fn format_json(timeline: &PieceTimeline) -> Result<String, MstError> {
    serde_json::to_string_pretty(timeline).map_err(|source| MstError::TimelineJson {
        id: timeline.id.clone(),
        source,
    })
}

#[cfg(test)]
mod tests;
