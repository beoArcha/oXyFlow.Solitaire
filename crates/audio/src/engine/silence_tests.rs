use std::sync::Arc;

use super::*;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const SECOND: usize = RATE as usize;
const BLOCK: usize = 512;

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    engine.fill(&mut out);
    out
}

fn with_music(lib: &Arc<Library>, level: u8) -> Engine {
    let mut engine = Engine::new(Arc::clone(lib), 1);
    engine.apply(Command::Configure(music_level(lib, level)));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));
    engine
}

fn music_level(lib: &Library, level: u8) -> Mix {
    lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("music", true, level)],
    ))
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |acc, s| acc.max(s.abs()))
}

#[test]
fn music_at_level_zero_is_idle_from_the_start_and_once_its_gain_has_settled() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));

    let engine = with_music(&lib, 0);
    assert!(engine.current_music().is_some());
    assert!(engine.is_silent());

    let mut lowered = with_music(&lib, 60);
    assert!(!lowered.is_silent());
    lowered.apply(Command::Configure(music_level(&lib, 0)));
    assert!(!lowered.is_silent());
    let _ = render(&mut lowered, SECOND / 20);
    assert!(lowered.is_silent());
}

#[test]
fn music_faded_or_held_during_a_win_is_not_idle() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = with_music(&lib, 80);
    let _ = render(&mut engine, BLOCK);
    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    for _ in 0..80 {
        let _ = render(&mut engine, BLOCK);
        assert!(!engine.is_silent());
    }
}

#[test]
fn cue_stops_after_note_missing_effect_in_style_is_silent_and_is_silent_tracks_all_voices() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));

    let mut engine = Engine::new(Arc::clone(&lib), 1);
    engine.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("music", false, 100)],
    ))));
    assert!(engine.is_silent());

    engine.apply(Command::Play(lib.sound("card_pick").unwrap()));
    assert!(!engine.is_silent());
    let sounding = render(&mut engine, SECOND / 4);
    assert!(peak(&sounding) > 0.05);
    let after = render(&mut engine, SECOND);
    assert_eq!(peak(&after[SECOND / 2..]), 0.0);
    assert!(engine.is_silent());

    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    assert!(!engine.is_silent());
    let _ = render(&mut engine, SECOND);
    assert!(engine.is_silent());

    engine.apply(Command::Configure(lib.mix(&settings_with(
        "retro",
        100,
        true,
        &[("music", false, 100)],
    ))));
    engine.apply(Command::Play(lib.sound("menu_select").unwrap()));
    assert!(engine.is_silent());
    assert!(render(&mut engine, SECOND / 4).iter().all(|s| *s == 0.0));
}
