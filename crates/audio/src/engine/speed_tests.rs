use std::sync::Arc;
use std::time::Duration;

use super::*;
use crate::settings::Settings;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};
use oxysol_music::{DEFAULT_SPEED_PERCENT, MAX_SPEED_PERCENT, MIN_SPEED_PERCENT};

const SECOND: usize = RATE as usize;

fn library() -> Arc<Library> {
    Arc::new(load_bundle(&TestBundle::new()))
}

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0_f32; samples];
    engine.fill(&mut out);
    out
}

fn engine_with(lib: &Arc<Library>, settings: &Settings) -> Engine {
    let mut engine = Engine::new(Arc::clone(lib), 1);
    engine.apply(Command::Configure(lib.mix(settings)));
    engine
}

fn quiet(style: &str) -> Settings {
    settings_with(style, 100, true, &[("music", false, 100)])
}

fn seq_length(lib: &Library, id: &str) -> u64 {
    lib.sound(id)
        .and_then(|key| lib.shared_entry(key))
        .and_then(|entry| lib.entry_sequence(entry))
        .expect("piece sequence")
        .length()
}

fn start_piece(engine: &mut Engine, lib: &Library, id: u32, piece: &str) {
    let len = seq_length(lib, piece);
    let margin = Duration::from_secs(1);
    let limit = Duration::from_secs_f64(len as f64 / f64::from(RATE)) + margin;
    let mut clips = [None; MAX_CLIPS];
    clips[0] = lib.clip(piece, limit);
    engine.apply(Command::Audition(Audition { id, clips }));
}

#[test]
fn audition_at_100_percent_matches_default_sample_for_sample() {
    let lib = library();
    let mut base = engine_with(&lib, &quiet("default"));
    start_piece(&mut base, &lib, 1, "jazz_001");
    let expected = render(&mut base, SECOND * 2);

    let mut engine = engine_with(&lib, &quiet("default"));
    engine.apply(Command::AuditionSpeed(DEFAULT_SPEED_PERCENT));
    start_piece(&mut engine, &lib, 1, "jazz_001");
    let actual = render(&mut engine, SECOND * 2);
    assert_eq!(actual, expected);
}

#[test]
fn audition_at_50_percent_doubles_length_without_cutting_at_clip_limit() {
    let lib = library();
    let len = seq_length(&lib, "jazz_001");
    let mut engine = engine_with(&lib, &quiet("default"));
    engine.apply(Command::AuditionSpeed(MIN_SPEED_PERCENT));
    start_piece(&mut engine, &lib, 1, "jazz_001");

    let mut elapsed = 0u64;
    let max_samples = len * 2 + RATE as u64;
    while engine.finished_audition() == 0 && elapsed < max_samples {
        let step = 4096.min((max_samples - elapsed) as usize);
        render(&mut engine, step);
        elapsed += step as u64;
    }
    assert_eq!(engine.finished_audition(), 1);
    assert!(
        elapsed >= len * 2 && elapsed <= len * 2 + 8192,
        "expected ~{}, got {elapsed}",
        len * 2
    );
}

#[test]
fn seeking_and_next_piece_keep_speed_and_do_not_affect_game_music() {
    let lib = library();
    let mut engine = engine_with(&lib, &Settings::default());
    engine.apply(Command::Scene(lib.tag("in-game")));
    let bg_start = engine.music.position().unwrap();
    engine.apply(Command::AuditionSpeed(MAX_SPEED_PERCENT));
    assert_eq!(engine.music.speed_percent(), DEFAULT_SPEED_PERCENT);
    assert_eq!(engine.win.speed_percent(), DEFAULT_SPEED_PERCENT);

    start_piece(&mut engine, &lib, 1, "jazz_001");
    assert_eq!(engine.audition_speed(), MAX_SPEED_PERCENT);
    render(&mut engine, SECOND);
    let pos = engine.audition_position().unwrap();
    let expected = SECOND as u64 * 3 / 2;
    assert!(
        pos.abs_diff(expected) <= 64,
        "pos={pos}, expected={expected}"
    );

    engine.apply(Command::SeekAudition(SeekAudition {
        id: 1,
        position: (SECOND * 2) as u64,
    }));
    assert_eq!(engine.audition_position(), Some((SECOND * 2) as u64));
    assert_eq!(engine.audition_speed(), MAX_SPEED_PERCENT);

    start_piece(&mut engine, &lib, 2, "jazz_001");
    assert_eq!(engine.audition_speed(), MAX_SPEED_PERCENT);

    engine.apply(Command::AuditionSpeed(DEFAULT_SPEED_PERCENT));
    assert_eq!(engine.audition_speed(), DEFAULT_SPEED_PERCENT);
    assert!(bg_start == 0);
}
