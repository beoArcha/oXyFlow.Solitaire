//! Offline `.mst` sheet rendering to WAV (`cargo xtask mst render`).

mod measure;
mod sections;
mod styles;

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use oxysol_mst::Sheet;
use oxysol_music::Sequence;

use super::error::{Diagnostic, MstError};
use super::scan::{audio_dir, display_rel};
use super::wav;
pub(super) use measure::SectionReport;
use measure::measure_render;
use sections::section_ranges;
use styles::load_styles;

pub(super) const SAMPLE_RATE: u32 = 44_100;
pub(super) const MAX_STYLE_LOUDNESS_DIFF_DB: f64 = 4.0;
pub(super) const MAX_TAIL_SECONDS: f64 = 5.0;

const TARGET_DIR: &str = "target";
const AUDIO_OUT_DIR: &str = "audio";
const WAV_EXTENSION: &str = "wav";
const FALLBACK_SLUG: &str = "sheet";

#[derive(Debug, Clone)]
pub(super) struct RenderMetrics {
    pub style_id: String,
    pub wav_path: PathBuf,
    #[cfg(test)]
    pub wav_bytes: Vec<u8>,
    pub total_samples: usize,
    pub max_voices: usize,
    pub peak_before_limiter: f32,
    pub loudness_db: f64,
    pub ends_silent: bool,
    pub sections: Vec<SectionReport>,
}

#[derive(Debug, Clone)]
pub(super) struct RenderReport {
    pub sheet_display: String,
    pub styles: Vec<RenderMetrics>,
}

pub(super) fn render_at(
    root: &Path,
    file: &Path,
    style_filter: Option<&str>,
    write_wav: bool,
) -> Result<RenderReport, MstError> {
    let sheet_path = resolve_sheet_path(root, file);
    let sheet_display = display_rel(root, &sheet_path);
    let (sheet, midi_bytes) = compile_sheet(root, &sheet_path)?;
    let loaded_styles = load_styles(root, style_filter)?;
    let ranges = section_ranges(&sheet);
    let sequence = Arc::new(
        Sequence::from_midi(&midi_bytes, SAMPLE_RATE).map_err(|source| MstError::Sequence {
            path: sheet_path.clone(),
            source,
        })?,
    );

    let mut results = Vec::with_capacity(loaded_styles.len());
    for style in loaded_styles {
        let measured = measure_render(
            Arc::clone(&sequence),
            style.kit,
            sheet.kind,
            &ranges,
            &sheet_path,
        )?;
        let wav_path = output_wav_path(root, &sheet_path, &style.id);
        #[cfg(test)]
        let mut wav_bytes = Vec::new();
        if write_wav {
            let encoded = wav::encode_wav_i16_mono(&measured.samples, SAMPLE_RATE);
            write_wav_file(&wav_path, &encoded)?;
            #[cfg(test)]
            {
                wav_bytes = encoded;
            }
        }
        results.push(RenderMetrics {
            style_id: style.id,
            wav_path,
            #[cfg(test)]
            wav_bytes,
            total_samples: measured.samples.len(),
            max_voices: measured.max_voices,
            peak_before_limiter: measured.peak_before_limiter,
            loudness_db: measured.loudness_db,
            ends_silent: measured.ends_silent,
            sections: measured.sections,
        });
    }

    Ok(RenderReport {
        sheet_display,
        styles: results,
    })
}

pub(super) fn print_report(root: &Path, report: &RenderReport) {
    println!(
        "loudness: RMS in dBFS (after engine gain and limiter); peak: linear amplitude before the synth limiter"
    );
    for item in &report.styles {
        let wav_rel = display_rel(root, &item.wav_path);
        println!("{} [{}] -> {wav_rel}", report.sheet_display, item.style_id);
        println!(
            "  file: start 0.00s, length {:.2}s, most voices {}, peak before limiter {:.3}, loudness {}",
            samples_to_seconds(item.total_samples),
            item.max_voices,
            item.peak_before_limiter,
            format_db(item.loudness_db),
        );
        if !item.ends_silent {
            println!("  the end is not silent within {MAX_TAIL_SECONDS:.1}s after the last note");
        }
        for section in &item.sections {
            println!(
                "  section {}: start {:.2}s, length {:.2}s, most voices {}, peak before limiter {:.3}, loudness {}",
                section.name,
                samples_to_seconds(section.start_sample),
                samples_to_seconds(section.length_samples),
                section.max_voices,
                section.peak_before_limiter,
                format_db(section.loudness_db),
            );
        }
    }
    if let Some(spread) = style_loudness_spread(&report.styles) {
        println!(
            "style loudness spread: {spread:.2} dB (limit {MAX_STYLE_LOUDNESS_DIFF_DB:.1} dB)"
        );
    }
}

pub(super) fn style_loudness_spread(styles: &[RenderMetrics]) -> Option<f64> {
    if styles.len() < 2 {
        return None;
    }
    let min_db = styles
        .iter()
        .map(|s| s.loudness_db)
        .fold(f64::INFINITY, f64::min);
    let max_db = styles
        .iter()
        .map(|s| s.loudness_db)
        .fold(f64::NEG_INFINITY, f64::max);
    if min_db == f64::NEG_INFINITY && max_db == f64::NEG_INFINITY {
        Some(0.0)
    } else if min_db.is_finite() && max_db.is_finite() {
        Some(max_db - min_db)
    } else {
        Some(f64::INFINITY)
    }
}

fn resolve_sheet_path(root: &Path, file: &Path) -> PathBuf {
    if file.is_absolute() {
        file.to_path_buf()
    } else {
        root.join(file)
    }
}

fn compile_sheet(root: &Path, sheet_path: &Path) -> Result<(Sheet, Vec<u8>), MstError> {
    let rel = display_rel(root, sheet_path);
    let raw = fs::read_to_string(sheet_path).map_err(|source| MstError::Io {
        path: sheet_path.to_path_buf(),
        source,
    })?;
    let sheet = match oxysol_mst::parse(&raw) {
        Ok(sheet) => sheet,
        Err(problems) => {
            for problem in &problems {
                let diag = Diagnostic::new(
                    rel.clone(),
                    problem.line,
                    problem.column,
                    problem.kind.to_string(),
                );
                eprintln!("{diag}");
            }
            return Err(MstError::Failed {
                count: problems.len(),
            });
        }
    };
    let bytes = oxysol_mst::compile(&sheet);
    Ok((sheet, bytes))
}

fn samples_to_seconds(samples: usize) -> f64 {
    samples as f64 / f64::from(SAMPLE_RATE)
}

fn format_db(db: f64) -> String {
    if db.is_finite() {
        format!("{db:.1} dBFS")
    } else {
        "-inf dBFS".to_owned()
    }
}

fn output_wav_path(root: &Path, sheet_path: &Path, style_id: &str) -> PathBuf {
    let audio_root = audio_dir(root);
    let slug = match sheet_path.strip_prefix(&audio_root) {
        Ok(rel) => slug_from_rel(&rel.with_extension("")),
        Err(_) => sanitize_slug(
            sheet_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(FALLBACK_SLUG),
        ),
    };
    let clean_style = sanitize_slug(style_id);
    root.join(TARGET_DIR)
        .join(AUDIO_OUT_DIR)
        .join(format!("{slug}-{clean_style}.{WAV_EXTENSION}"))
}

fn slug_from_rel(rel: &Path) -> String {
    let parts: Vec<String> = rel
        .components()
        .filter_map(|component| match component {
            Component::Normal(segment) => Some(sanitize_slug(&segment.to_string_lossy())),
            _ => None,
        })
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        FALLBACK_SLUG.to_owned()
    } else {
        parts.join("-")
    }
}

fn sanitize_slug(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        FALLBACK_SLUG.to_owned()
    } else {
        cleaned
    }
}

fn write_wav_file(path: &Path, bytes: &[u8]) -> Result<(), MstError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| MstError::Write {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, bytes).map_err(|source| MstError::Write {
        path: path.to_path_buf(),
        source,
    })
}
