use std::sync::Arc;
use std::time::Duration;

use super::*;
use crate::settings::Settings;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const SECOND: usize = RATE as usize;
const PIECE_LIMIT: Duration = Duration::from_secs(10);

fn library() -> Arc<Library> {
    Arc::new(load_bundle(&TestBundle::new()))
}

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0_f32; samples];
    engine.fill(&mut out);
    out
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0_f32, |acc, s| acc.max(s.abs()))
}

fn max_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0_f32, f32::max)
}

fn engine_with(lib: &Arc<Library>, settings: &Settings) -> Engine {
    let mut engine = Engine::new(Arc::clone(lib), 1);
    engine.apply(Command::Configure(lib.mix(settings)));
    engine
}

fn quiet(style: &str) -> Settings {
    settings_with(style, 100, true, &[("music", false, 100)])
}

fn start_piece(engine: &mut Engine, lib: &Library, id: u32, piece: &str) {
    let mut clips = [None; MAX_CLIPS];
    clips[0] = lib.clip(piece, PIECE_LIMIT);
    engine.apply(Command::Audition(Audition { id, clips }));
}

#[test]
fn seek_moves_to_start_middle_and_end_and_publishes_finished_once() {
    let lib = library();
    let mut engine = engine_with(&lib, &quiet("default"));
    start_piece(&mut engine, &lib, 3, "jazz_001");
    render(&mut engine, SECOND / 2);

    engine.apply(Command::SeekAudition(SeekAudition {
        id: 3,
        position: (SECOND * 2) as u64,
    }));
    assert_eq!(engine.audition_position(), Some((SECOND * 2) as u64));
    assert_eq!(engine.finished_audition(), 0);
    assert!(peak(&render(&mut engine, SECOND / 5)) > 0.01);

    engine.apply(Command::SeekAudition(SeekAudition { id: 3, position: 0 }));
    assert_eq!(engine.audition_position(), Some(0));
    assert_eq!(engine.finished_audition(), 0);

    engine.apply(Command::SeekAudition(SeekAudition {
        id: 3,
        position: (SECOND * 20) as u64,
    }));
    assert_eq!(engine.audition_position(), None);
    assert_eq!(engine.finished_audition(), 3);
    render(&mut engine, SECOND / 10);
    assert!(engine.is_silent());
}

#[test]
fn seeking_back_resets_the_clip_limit_so_the_piece_does_not_cut_early() {
    let lib = library();
    let mut engine = engine_with(&lib, &quiet("default"));
    start_piece(&mut engine, &lib, 1, "jazz_001");
    let seq_len = lib
        .sound("jazz_001")
        .and_then(|key| lib.shared_entry(key))
        .and_then(|entry| lib.entry_sequence(entry))
        .expect("jazz_001 sequence")
        .length();
    render(&mut engine, SECOND * 2);
    engine.apply(Command::SeekAudition(SeekAudition { id: 1, position: 0 }));
    let remaining = usize::try_from(seq_len).expect("fits") - 512;
    render(&mut engine, remaining);
    assert_eq!(engine.finished_audition(), 0);
    assert!(engine.audition_position().is_some());
}

#[test]
fn style_and_level_changes_after_a_seek_keep_the_jumped_position() {
    let lib = library();
    let mut engine = engine_with(&lib, &quiet("default"));
    start_piece(&mut engine, &lib, 2, "jazz_001");
    engine.apply(Command::SeekAudition(SeekAudition {
        id: 2,
        position: SECOND as u64,
    }));
    engine.apply(Command::Configure(lib.mix(&quiet("retro"))));
    assert_eq!(engine.audition_position(), Some(SECOND as u64));
    let half = settings_with("retro", 50, true, &[("music", false, 100)]);
    engine.apply(Command::Configure(lib.mix(&half)));
    assert_eq!(engine.audition_position(), Some(SECOND as u64));
    assert!(peak(&render(&mut engine, 2_048)) > 0.01);
}

#[test]
fn stale_seek_id_and_background_music_are_isolated() {
    let lib = library();
    let mut engine = engine_with(&lib, &Settings::default());
    engine.apply(Command::Scene(lib.tag("in-game")));
    let bg_before = render(&mut engine, SECOND / 4);
    assert!(peak(&bg_before) > 0.01);
    let bg_pos_before = engine.music.position();

    engine.apply(Command::HoldMusic(true));
    render(&mut engine, SECOND / 4);
    let held_pos = engine.music.position();

    start_piece(&mut engine, &lib, 10, "jazz_001");
    engine.apply(Command::SeekAudition(SeekAudition {
        id: 9,
        position: SECOND as u64,
    }));
    assert_eq!(engine.audition_position(), Some(0));
    engine.apply(Command::SeekAudition(SeekAudition {
        id: 10,
        position: SECOND as u64,
    }));
    assert_eq!(engine.audition_position(), Some(SECOND as u64));
    assert_eq!(engine.music.position(), held_pos);
    assert!(bg_pos_before.is_some());
}

#[test]
fn jumping_has_no_excessive_step_in_both_styles() {
    let lib = library();
    for style in ["default", "retro"] {
        let mut normal_engine = engine_with(&lib, &quiet(style));
        start_piece(&mut normal_engine, &lib, 1, "jazz_001");
        let normal = render(&mut normal_engine, SECOND * 2);
        let normal_step = max_step(&normal);

        let mut seek_engine = engine_with(&lib, &quiet(style));
        start_piece(&mut seek_engine, &lib, 1, "jazz_001");
        let mut samples = render(&mut seek_engine, SECOND / 4);
        let jump_at = samples.len();
        seek_engine.apply(Command::SeekAudition(SeekAudition {
            id: 1,
            position: (SECOND + SECOND / 4) as u64,
        }));
        samples.extend(render(&mut seek_engine, SECOND / 10));
        let jump_step = max_step(&samples[jump_at - 8..jump_at + 512]);
        assert!(
            jump_step <= normal_step * 1.25 + 0.01,
            "{style}: jump_step={jump_step}, normal_step={normal_step}"
        );
    }
}
