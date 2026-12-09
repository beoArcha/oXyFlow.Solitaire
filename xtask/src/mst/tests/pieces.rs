use std::fs;
use std::path::Path;
use std::time::Instant;

use oxysol_mst::SheetKind;

use super::super::render::{
    MAX_STYLE_LOUDNESS_DIFF_DB, MAX_TAIL_SECONDS, render_at, style_loudness_spread,
};
use super::super::scan::{audio_dir, collect_audio_files, display_rel};
use crate::check::workspace_root;

const MAX_VOICES: usize = 32;
const MAX_PEAK_BEFORE_LIMITER: f32 = 1.0;

#[test]
fn every_music_and_win_piece_meets_balance_limits_in_every_style() {
    let started = Instant::now();
    let repo = workspace_root().unwrap();
    let files = collect_audio_files(&audio_dir(&repo)).unwrap();

    let mut piece_paths = Vec::new();
    for path in &files.mst {
        let raw = fs::read_to_string(path).unwrap();
        let sheet = oxysol_mst::parse(&raw).unwrap();
        if matches!(sheet.kind, SheetKind::Music | SheetKind::Win) {
            piece_paths.push(path.clone());
        }
    }
    assert!(
        !piece_paths.is_empty(),
        "expected at least one music or win sheet under assets/audio/"
    );

    let failures: Vec<String> = std::thread::scope(|scope| {
        let handles: Vec<_> = piece_paths
            .iter()
            .map(|path| scope.spawn(|| check_piece(&repo, path)))
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("piece check thread panicked"))
            .collect()
    });

    eprintln!(
        "piece_tests: checked {} music/win sheet(s) in {:.2}s",
        piece_paths.len(),
        started.elapsed().as_secs_f64()
    );
    assert!(
        failures.is_empty(),
        "piece balance failures:\n{}",
        failures.join("\n")
    );
}

fn check_piece(repo: &Path, path: &Path) -> Vec<String> {
    let mut failures = Vec::new();
    let rel = display_rel(repo, path);
    let report = render_at(repo, path, None, false).unwrap();

    for item in &report.styles {
        if item.max_voices > MAX_VOICES {
            failures.push(format!(
                "{rel} [{}]: voices {} exceeds limit {MAX_VOICES}",
                item.style_id, item.max_voices
            ));
        }
        if item.peak_before_limiter > MAX_PEAK_BEFORE_LIMITER {
            failures.push(format!(
                "{rel} [{}]: peak before limiter {:.3} exceeds limit {MAX_PEAK_BEFORE_LIMITER:.1}",
                item.style_id, item.peak_before_limiter
            ));
        }
        if !item.ends_silent {
            failures.push(format!(
                "{rel} [{}]: the end is not silent within {MAX_TAIL_SECONDS:.1}s after the last note",
                item.style_id
            ));
        }
    }

    if let Some(spread) = style_loudness_spread(&report.styles)
        && spread > MAX_STYLE_LOUDNESS_DIFF_DB
    {
        let styles_summary: Vec<String> = report
            .styles
            .iter()
            .map(|s| format!("{}={:.1} dBFS", s.style_id, s.loudness_db))
            .collect();
        failures.push(format!(
            "{rel} [{}]: loudness difference {spread:.2} dB exceeds limit {MAX_STYLE_LOUDNESS_DIFF_DB:.1} dB",
            styles_summary.join(", ")
        ));
    }

    failures
}
