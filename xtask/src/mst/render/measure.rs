//! Sample rendering, voice tracking and per-section audio metrics.

use std::path::Path;
use std::sync::Arc;

use oxysol_mst::SheetKind;
use oxysol_music::{EventKind, Kit, Sequence, Synth};

use super::super::error::MstError;
use super::sections::SectionRange;
use super::{MAX_TAIL_SECONDS, SAMPLE_RATE};

/// Above the engine limit, so that a sheet with too many voices is counted and not cut.
const VOICE_PROBE_LIMIT: usize = 64;
/// The loudest last sample that still counts as silence, about -80 dBFS.
const END_SILENCE_PEAK: f32 = 1e-4;
const RENDER_CHUNK: usize = 4096;
/// The gain `oxysol_audio::Engine` gives to music, so that the WAV sounds as in the game.
const MUSIC_GAIN: f32 = 0.5;
const FULL_CHANNEL_GAIN: f32 = 1.0;

#[derive(Debug, Clone)]
pub(in super::super) struct SectionReport {
    pub name: String,
    pub start_sample: usize,
    pub length_samples: usize,
    pub max_voices: usize,
    pub peak_before_limiter: f32,
    pub loudness_db: f64,
}

pub(in super::super) struct MeasuredRender {
    pub samples: Vec<f32>,
    pub max_voices: usize,
    pub peak_before_limiter: f32,
    pub loudness_db: f64,
    pub ends_silent: bool,
    pub sections: Vec<SectionReport>,
}

#[derive(Debug, Clone, Default)]
struct SectionAcc {
    max_voices: usize,
    max_synth_abs: f32,
    sum_squares: f64,
    count: usize,
}

struct Recorder<'a> {
    ranges: &'a [SectionRange],
    note_ons: Vec<usize>,
    max_total: usize,
    channel_gain: f32,
    samples: Vec<f32>,
    file: SectionAcc,
    sections: Vec<SectionAcc>,
    section: usize,
    note: usize,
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
    let mut recorder = Recorder {
        ranges,
        note_ons: note_on_samples(&sequence),
        max_total: sequence_samples.saturating_add(max_tail),
        channel_gain,
        samples: Vec::with_capacity(sequence_samples),
        file: SectionAcc::default(),
        sections: vec![SectionAcc::default(); ranges.len()],
        section: 0,
        note: 0,
    };
    let mut chunk = vec![0.0f32; RENDER_CHUNK];
    while !synth.is_finished() && recorder.samples.len() < recorder.max_total {
        recorder.step(&mut synth, &mut chunk);
    }

    let tail_ended = synth.is_finished();
    let Recorder {
        mut samples,
        file,
        sections,
        ..
    } = recorder;
    if tail_ended {
        trim_tail_zeros(&mut samples, sequence_samples);
    }
    let end_peak = samples.last().copied().unwrap_or(0.0).abs();

    Ok(MeasuredRender {
        loudness_db: rms_db(file.sum_squares, samples.len()),
        samples,
        max_voices: file.max_voices,
        peak_before_limiter: pre_limiter_sample(file.max_synth_abs),
        ends_silent: tail_ended && end_peak <= END_SILENCE_PEAK,
        sections: build_section_reports(ranges, &sections),
    })
}

impl SectionAcc {
    fn add(&mut self, synth_abs: f32, square: f64) {
        self.max_synth_abs = self.max_synth_abs.max(synth_abs);
        self.sum_squares += square;
        self.count += 1;
    }
}

impl Recorder<'_> {
    /// Renders up to the next note or section. A note or a section starts with a step of one
    /// sample, because the voices can only be counted between two fills.
    fn step(&mut self, synth: &mut Synth, chunk: &mut [f32]) {
        let pos = self.samples.len();
        while self
            .ranges
            .get(self.section)
            .is_some_and(|range| pos >= range.end)
        {
            self.section += 1;
        }
        while self.note_ons.get(self.note).is_some_and(|&at| at < pos) {
            self.note += 1;
        }
        let range = self.ranges.get(self.section);
        let counts_voices = self.note_ons.get(self.note) == Some(&pos)
            || range.is_some_and(|range| range.start == pos);
        let length = if counts_voices { 1 } else { self.span(pos) };

        let rendered = &mut chunk[..length];
        synth.fill(rendered);
        if counts_voices {
            self.record_voices(synth.active_voices());
        }
        self.record_samples(rendered);
    }

    fn span(&self, pos: usize) -> usize {
        let next_note = self.note_ons.get(self.note).copied();
        let section_end = self.ranges.get(self.section).map(|range| range.end);
        [next_note, section_end]
            .into_iter()
            .flatten()
            .fold(self.max_total.min(pos + RENDER_CHUNK), usize::min)
            .saturating_sub(pos)
            .max(1)
    }

    fn record_voices(&mut self, voices: usize) {
        self.file.max_voices = self.file.max_voices.max(voices);
        if let Some(section) = self.sections.get_mut(self.section) {
            section.max_voices = section.max_voices.max(voices);
        }
    }

    fn record_samples(&mut self, rendered: &[f32]) {
        let mut section = self.sections.get_mut(self.section);
        for &synth_sample in rendered {
            let out = (synth_sample * self.channel_gain).tanh();
            let square = f64::from(out) * f64::from(out);
            self.samples.push(out);
            self.file.add(synth_sample.abs(), square);
            if let Some(section) = section.as_deref_mut() {
                section.add(synth_sample.abs(), square);
            }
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
