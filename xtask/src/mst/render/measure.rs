//! Sample rendering, voice tracking and per-section audio metrics.

use std::path::Path;
use std::sync::Arc;

use oxysol_mst::{Sheet, SheetKind, TICKS_PER_QUARTER};
use oxysol_music::{EventKind, Kit, Sequence, Synth};

use super::super::error::MstError;
use super::{MAX_TAIL_SECONDS, SAMPLE_RATE};

const VOICE_PROBE_LIMIT: usize = 64;
const RENDER_CHUNK: usize = 4096;
const MUSIC_GAIN: f32 = 0.5;
const FULL_CHANNEL_GAIN: f32 = 1.0;
const MICROSECONDS_PER_MINUTE: u64 = 60_000_000;
const MICROS_PER_SECOND: u128 = 1_000_000;

#[derive(Debug, Clone)]
pub(in super::super) struct SectionReport {
    pub name: String,
    pub start_sample: usize,
    pub length_samples: usize,
    pub max_voices: usize,
    pub peak_before_limiter: f32,
    pub loudness_db: f64,
}

#[derive(Debug, Clone)]
pub(super) struct SectionRange {
    pub name: String,
    pub start: usize,
    pub end: usize,
}

pub(in super::super) struct MeasuredRender {
    pub samples: Vec<f32>,
    pub max_voices: usize,
    pub peak_before_limiter: f32,
    pub loudness_db: f64,
    #[cfg(test)]
    pub end_peak: f32,
    #[cfg(test)]
    pub tail_ended: bool,
    pub sections: Vec<SectionReport>,
}

#[derive(Debug, Clone, Default)]
struct SectionAcc {
    max_voices: usize,
    max_synth_abs: f32,
    sum_squares: f64,
    count: usize,
}

struct RenderCursor {
    pos: usize,
    sec_idx: usize,
    note_idx: usize,
}

pub(super) fn section_ranges(sheet: &Sheet) -> Vec<SectionRange> {
    if sheet.time.is_none() {
        return Vec::new();
    }
    let tempo_micros = MICROSECONDS_PER_MINUTE / u64::from(sheet.tempo);
    let ticks_per_beat = u64::from(TICKS_PER_QUARTER);
    let mut tick = 0u64;
    let mut ranges = Vec::with_capacity(sheet.order.len());
    for name in &sheet.order {
        let Some(section) = sheet.section(name) else {
            continue;
        };
        let start = tick_to_sample(tick, tempo_micros, ticks_per_beat);
        tick = tick.saturating_add(u64::from(section.length_ticks));
        let end = tick_to_sample(tick, tempo_micros, ticks_per_beat);
        ranges.push(SectionRange {
            name: section.name.clone(),
            start,
            end,
        });
    }
    ranges
}

pub(super) fn measure_render(
    sequence: Arc<Sequence>,
    kit: Kit,
    kind: SheetKind,
    ranges: &[SectionRange],
    sheet_path: &Path,
) -> Result<MeasuredRender, MstError> {
    let mut synth = Synth::with_voice_limit(SAMPLE_RATE, VOICE_PROBE_LIMIT, kit);
    synth
        .start(Arc::clone(&sequence))
        .map_err(|source| MstError::Synth {
            path: sheet_path.to_path_buf(),
            source,
        })?;
    let channel_gain = if kind == SheetKind::Music {
        MUSIC_GAIN
    } else {
        FULL_CHANNEL_GAIN
    };
    let sequence_samples = usize::try_from(sequence.length()).unwrap_or(usize::MAX);
    let max_tail = (MAX_TAIL_SECONDS * f64::from(SAMPLE_RATE)).round() as usize;
    let max_total = sequence_samples.saturating_add(max_tail);
    let note_ons = note_on_samples(&sequence);

    let mut accs = vec![SectionAcc::default(); ranges.len()];
    let mut samples = Vec::with_capacity(sequence_samples);
    let mut file_acc = SectionAcc::default();
    let mut chunk = vec![0.0f32; RENDER_CHUNK];
    let mut state = RenderCursor {
        pos: 0,
        sec_idx: 0,
        note_idx: 0,
    };

    while !synth.is_finished() && state.pos < max_total {
        step_render(
            &mut synth,
            &note_ons,
            ranges,
            max_total,
            channel_gain,
            &mut chunk,
            &mut samples,
            &mut file_acc,
            &mut accs,
            &mut state,
        );
    }

    let tail_ended = synth.is_finished();
    if tail_ended {
        trim_tail_zeros(&mut samples, sequence_samples);
    }
    #[cfg(test)]
    let end_peak = samples.last().copied().unwrap_or(0.0).abs();
    let sections = build_section_reports(ranges, &accs);

    Ok(MeasuredRender {
        loudness_db: rms_db(file_acc.sum_squares, samples.len()),
        samples,
        max_voices: file_acc.max_voices,
        peak_before_limiter: pre_limiter_sample(file_acc.max_synth_abs),
        #[cfg(test)]
        end_peak,
        #[cfg(test)]
        tail_ended,
        sections,
    })
}

fn tick_to_sample(tick: u64, tempo_micros: u64, ticks_per_beat: u64) -> usize {
    let divisor = u128::from(ticks_per_beat) * MICROS_PER_SECOND;
    let elapsed = u128::from(tick) * u128::from(tempo_micros);
    let samples = (elapsed * u128::from(SAMPLE_RATE) + divisor / 2) / divisor;
    usize::try_from(samples).unwrap_or(usize::MAX)
}

#[allow(
    clippy::too_many_arguments,
    reason = "internal step helper avoids repeating borrow bundles across the render loop"
)]
fn step_render(
    synth: &mut Synth,
    note_ons: &[usize],
    ranges: &[SectionRange],
    max_total: usize,
    channel_gain: f32,
    chunk: &mut [f32],
    samples: &mut Vec<f32>,
    file_acc: &mut SectionAcc,
    accs: &mut [SectionAcc],
    state: &mut RenderCursor,
) {
    while ranges
        .get(state.sec_idx)
        .is_some_and(|sec| state.pos >= sec.end)
    {
        state.sec_idx += 1;
    }
    let at_section_start = ranges
        .get(state.sec_idx)
        .is_some_and(|sec| state.pos == sec.start);
    while note_ons
        .get(state.note_idx)
        .is_some_and(|&sample| sample < state.pos)
    {
        state.note_idx += 1;
    }

    let at_note_on = note_ons.get(state.note_idx).copied() == Some(state.pos);
    if at_note_on {
        state.note_idx += 1;
    }
    let count = if at_note_on || at_section_start {
        1
    } else {
        next_span_len(
            state.pos,
            note_ons.get(state.note_idx),
            ranges.get(state.sec_idx),
            max_total,
        )
    };

    let slice = &mut chunk[..count];
    synth.fill(slice);
    if at_note_on || at_section_start {
        record_voices(synth.active_voices(), file_acc, accs.get_mut(state.sec_idx));
    }
    accumulate_samples(
        slice,
        channel_gain,
        samples,
        file_acc,
        accs.get_mut(state.sec_idx),
    );
    state.pos += count;
}

fn next_span_len(
    pos: usize,
    next_note: Option<&usize>,
    section: Option<&SectionRange>,
    max_total: usize,
) -> usize {
    let mut stop = pos.saturating_add(RENDER_CHUNK).min(max_total);
    if let Some(&note_pos) = next_note {
        stop = stop.min(note_pos);
    }
    if let Some(sec) = section {
        stop = stop.min(sec.end);
    }
    stop.saturating_sub(pos).max(1)
}

fn record_voices(voices: usize, file_acc: &mut SectionAcc, section: Option<&mut SectionAcc>) {
    file_acc.max_voices = file_acc.max_voices.max(voices);
    if let Some(sec) = section {
        sec.max_voices = sec.max_voices.max(voices);
    }
}

fn accumulate_samples(
    slice: &[f32],
    channel_gain: f32,
    samples: &mut Vec<f32>,
    file_acc: &mut SectionAcc,
    mut section: Option<&mut SectionAcc>,
) {
    for &synth_sample in slice {
        let synth_abs = synth_sample.abs();
        let out_sample = (synth_sample * channel_gain).tanh();
        let sq = f64::from(out_sample) * f64::from(out_sample);
        samples.push(out_sample);
        file_acc.max_synth_abs = file_acc.max_synth_abs.max(synth_abs);
        file_acc.sum_squares += sq;
        file_acc.count += 1;
        if let Some(sec) = section.as_deref_mut() {
            sec.max_synth_abs = sec.max_synth_abs.max(synth_abs);
            sec.sum_squares += sq;
            sec.count += 1;
        }
    }
}

fn trim_tail_zeros(samples: &mut Vec<f32>, sequence_samples: usize) {
    while samples.len() > sequence_samples.saturating_add(1)
        && samples.last() == Some(&0.0)
        && samples.get(samples.len().saturating_sub(2)) == Some(&0.0)
    {
        samples.pop();
    }
}

fn pre_limiter_sample(synth_sample: f32) -> f32 {
    if synth_sample.abs() >= 1.0 {
        f32::INFINITY.copysign(synth_sample)
    } else {
        synth_sample.atanh()
    }
}

fn note_on_samples(sequence: &Sequence) -> Vec<usize> {
    let mut positions: Vec<usize> = sequence
        .events()
        .iter()
        .filter(|event| matches!(event.kind, EventKind::NoteOn { .. }))
        .filter_map(|event| usize::try_from(event.sample).ok())
        .collect();
    positions.dedup();
    positions
}

fn build_section_reports(ranges: &[SectionRange], accs: &[SectionAcc]) -> Vec<SectionReport> {
    ranges
        .iter()
        .zip(accs)
        .map(|(range, acc)| SectionReport {
            name: range.name.clone(),
            start_sample: range.start,
            length_samples: range.end.saturating_sub(range.start),
            max_voices: acc.max_voices,
            peak_before_limiter: pre_limiter_sample(acc.max_synth_abs),
            loudness_db: rms_db(acc.sum_squares, acc.count),
        })
        .collect()
}

fn rms_db(sum_squares: f64, count: usize) -> f64 {
    if count == 0 || sum_squares <= 0.0 {
        return f64::NEG_INFINITY;
    }
    20.0 * (sum_squares / count as f64).sqrt().log10()
}
