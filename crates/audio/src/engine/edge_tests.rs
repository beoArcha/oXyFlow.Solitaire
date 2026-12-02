use std::sync::Arc;

use super::*;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const SECOND: usize = RATE as usize;

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    engine.fill(&mut out);
    out
}

fn max_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn win_fade_out_and_resume_are_click_free() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let settings = settings_with(
        "default",
        100,
        true,
        &[("calm", false, 100), ("pop", false, 100)],
    );
    let mut engine = Engine::new(Arc::clone(&lib), 55);
    engine.apply(Command::Configure(lib.mix(&settings)));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));

    let before = render(&mut engine, SECOND / 4);
    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    let during = render(&mut engine, SECOND);
    let seam = (during[0] - before[before.len() - 1])
        .abs()
        .max(max_step(&during));
    assert!(seam <= 0.05, "win fade seam step was {seam}");
}

#[test]
fn disabling_current_genre_switches_piece_and_unrelated_genre_keeps_position() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 42);
    let initial = settings_with("default", 100, true, &[]);
    engine.apply(Command::Configure(lib.mix(&initial)));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));

    let first_piece = engine.current_music().expect("piece playing").to_owned();
    let _ = render(&mut engine, SECOND / 8);
    let pos = engine.music_samples_advanced();

    let unrelated = match first_piece.as_str() {
        "jazz_1" => "calm",
        _ => "jazz",
    };
    let keep_settings = settings_with("default", 100, true, &[(unrelated, false, 100)]);
    engine.apply(Command::Configure(lib.mix(&keep_settings)));
    assert_eq!(engine.current_music(), Some(first_piece.as_str()));
    assert_eq!(engine.music_samples_advanced(), pos);

    let playing_genre = match first_piece.as_str() {
        "jazz_1" => "jazz",
        "calm_1" => "calm",
        _ => "pop",
    };
    let drop_settings = settings_with("default", 100, true, &[(playing_genre, false, 100)]);
    engine.apply(Command::Configure(lib.mix(&drop_settings)));
    let next_piece = engine.current_music().expect("switched piece");
    assert_ne!(next_piece, first_piece);
}

#[test]
fn master_zero_is_silent_and_unknown_style_silences_all() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 1);

    let muted = settings_with("default", 0, true, &[]);
    engine.apply(Command::Configure(lib.mix(&muted)));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));
    engine.apply(Command::Play(lib.sound("card_pick").unwrap()));
    let silent = render(&mut engine, SECOND / 4);
    assert!(silent.iter().all(|s| *s == 0.0));

    let unmuted = settings_with("default", 100, true, &[]);
    engine.apply(Command::Configure(lib.mix(&unmuted)));
    let audible = render(&mut engine, SECOND / 4);
    assert!(audible.iter().any(|s| *s != 0.0));

    let bad_style = settings_with("nonexistent", 100, true, &[]);
    engine.apply(Command::Configure(lib.mix(&bad_style)));
    assert_eq!(engine.current_music(), None);
    let silent_again = render(&mut engine, SECOND / 4);
    assert!(silent_again.iter().all(|s| *s == 0.0));
}
