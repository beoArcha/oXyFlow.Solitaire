use std::sync::Arc;

use super::*;
use crate::settings::Settings;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const SECOND: usize = RATE as usize;

const fn assert_copy<T: Copy>() {}

#[test]
fn command_is_copy() {
    assert_copy::<Command>();
}

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    engine.fill(&mut out);
    out
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |acc, s| acc.max(s.abs()))
}

fn collect_playlist_order(
    lib: &Arc<Library>,
    seed: u64,
    settings: &Settings,
    count: usize,
) -> Vec<String> {
    let mut engine = Engine::new(Arc::clone(lib), seed);
    let mix = lib.mix(settings);
    let in_game = lib.tag("in-game").unwrap();
    engine.apply(Command::Configure(mix));
    engine.apply(Command::Scene(Some(in_game)));

    let mut order = Vec::with_capacity(count);
    let mut block = [0.0; BLOCK_FRAMES];
    while order.len() < count {
        let current = engine.current_music().expect("music playing").to_owned();
        order.push(current);
        let mut prev_samples = engine.music_samples_advanced();
        loop {
            engine.fill(&mut block);
            let now_samples = engine.music_samples_advanced();
            if now_samples < prev_samples {
                break;
            }
            prev_samples = now_samples;
        }
    }
    order
}

#[test]
fn playlist_order_is_deterministic_by_seed_and_never_repeats_immediately() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let settings = Settings::default();

    let first = collect_playlist_order(&lib, 42_001, &settings, 10);
    let second = collect_playlist_order(&lib, 42_001, &settings, 10);
    let other = collect_playlist_order(&lib, 42_002, &settings, 10);

    assert_eq!(first, second);
    assert_ne!(first, other);
    for pair in first.windows(2) {
        assert_ne!(pair[0], pair[1], "immediate repeat in {first:?}");
    }
}

#[test]
fn single_allowed_piece_repeats_and_empty_playlist_is_silent() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let single = settings_with(
        "default",
        100,
        true,
        &[("calm", false, 100), ("pop", false, 100)],
    );
    let order = collect_playlist_order(&lib, 9, &single, 4);
    assert_eq!(order, vec!["jazz_1", "jazz_1", "jazz_1", "jazz_1"]);

    let none = settings_with("default", 100, true, &[("music", false, 100)]);
    let mut engine = Engine::new(Arc::clone(&lib), 9);
    engine.apply(Command::Configure(lib.mix(&none)));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));
    assert_eq!(engine.current_music(), None);
    let out = render(&mut engine, SECOND / 2);
    assert!(out.iter().all(|s| *s == 0.0));
}

#[test]
fn scenes_switch_between_in_game_main_menu_and_silent() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 7);
    engine.apply(Command::Configure(lib.mix(&Settings::default())));

    assert_eq!(engine.current_music(), None);
    let initial = render(&mut engine, SECOND / 4);
    assert!(initial.iter().all(|s| *s == 0.0));

    let in_game = lib.tag("in-game").unwrap();
    let main_menu = lib.tag("main-menu").unwrap();

    engine.apply(Command::Scene(Some(in_game)));
    assert!(matches!(
        engine.current_music(),
        Some("jazz_1" | "calm_1" | "pop_1")
    ));
    assert!(peak(&render(&mut engine, SECOND / 4)) > 0.01);

    engine.apply(Command::Scene(Some(main_menu)));
    assert_eq!(engine.current_music(), Some("menu_1"));
    assert!(peak(&render(&mut engine, SECOND / 4)) > 0.01);

    engine.apply(Command::Scene(None));
    assert_eq!(engine.current_music(), None);
    let stopped = render(&mut engine, SECOND / 2);
    assert!(stopped[SECOND / 10..].iter().all(|s| *s == 0.0));
}

#[test]
fn style_change_keeps_piece_and_position_while_changing_timbre() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 123);

    let default_settings = settings_with(
        "default",
        100,
        true,
        &[("calm", false, 100), ("pop", false, 100)],
    );
    let retro_settings = settings_with(
        "retro",
        100,
        true,
        &[("calm", false, 100), ("pop", false, 100)],
    );

    engine.apply(Command::Configure(lib.mix(&default_settings)));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));
    assert_eq!(engine.current_music(), Some("jazz_1"));

    let before = render(&mut engine, SECOND / 4);
    let advanced_before = engine.music_samples_advanced();
    assert_eq!(advanced_before, (SECOND / 4) as u64);

    let mut reference_default = Engine::new(Arc::clone(&lib), 123);
    reference_default.apply(Command::Configure(lib.mix(&default_settings)));
    reference_default.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));
    let _ = render(&mut reference_default, SECOND / 4);
    let same_style_next = render(&mut reference_default, SECOND / 2);

    engine.apply(Command::Configure(lib.mix(&retro_settings)));
    assert_eq!(engine.current_music(), Some("jazz_1"));
    assert_eq!(engine.music_samples_advanced(), advanced_before);
    let retro_next = render(&mut engine, SECOND / 2);
    assert_eq!(
        engine.music_samples_advanced(),
        advanced_before + (SECOND / 2) as u64
    );
    assert_ne!(before, &retro_next[..SECOND / 4]);
    assert_ne!(same_style_next, retro_next);
}

#[test]
fn win_fades_music_out_holds_position_and_resumes_after_win() {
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

    let _ = render(&mut engine, SECOND / 4);
    let before_win = engine.music_samples_advanced();

    let win_key = lib.sound("drum_roll_1").unwrap();
    engine.apply(Command::Play(win_key));
    assert!(engine.is_win_playing());

    let fade_out_samples = (SECOND as f32 * 0.15) as usize;
    let _ = render(&mut engine, fade_out_samples);
    let held_pos = engine.music_samples_advanced();
    assert!(held_pos > before_win);
    assert!(held_pos < before_win + fade_out_samples as u64);
    assert!(engine.is_win_playing());

    let while_win = render(&mut engine, SECOND / 5);
    assert!(peak(&while_win) > 0.01);
    assert_eq!(engine.music_samples_advanced(), held_pos);

    while engine.is_win_playing() {
        let _ = render(&mut engine, BLOCK_FRAMES);
    }

    let resumed = render(&mut engine, SECOND / 4);
    assert!(peak(&resumed) > 0.01);
    assert!(engine.music_samples_advanced() > held_pos);
}

#[test]
fn win_with_fades_off_keeps_music_playing_uninterrupted() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let settings = settings_with(
        "default",
        100,
        false,
        &[("calm", false, 100), ("pop", false, 100)],
    );
    let mut engine = Engine::new(Arc::clone(&lib), 55);
    engine.apply(Command::Configure(lib.mix(&settings)));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));

    let _ = render(&mut engine, SECOND / 5);
    let before = engine.music_samples_advanced();

    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    assert!(engine.is_win_playing());

    let _ = render(&mut engine, SECOND / 4);
    assert_eq!(
        engine.music_samples_advanced(),
        before + (SECOND / 4) as u64
    );
}

#[test]
fn twenty_effect_cues_never_cut_a_win() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 1);
    engine.apply(Command::Configure(lib.mix(&Settings::default())));

    let win_key = lib.sound("drum_roll_1").unwrap();
    let pick_key = lib.sound("card_pick").unwrap();

    engine.apply(Command::Play(win_key));
    assert!(engine.is_win_playing());

    for _ in 0..20 {
        engine.apply(Command::Play(pick_key));
        let _ = render(&mut engine, BLOCK_FRAMES);
        assert!(engine.is_win_playing());
    }

    let win_only = {
        let mut isolated = Engine::new(Arc::clone(&lib), 1);
        isolated.apply(Command::Configure(lib.mix(&Settings::default())));
        isolated.apply(Command::Play(win_key));
        render(&mut isolated, 20 * BLOCK_FRAMES);
        isolated.is_win_playing()
    };
    assert_eq!(engine.is_win_playing(), win_only);
}

#[test]
fn stop_by_tag_stops_only_matching_sounds() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 1);
    engine.apply(Command::Configure(lib.mix(&Settings::default())));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));

    engine.apply(Command::Play(lib.sound("card_pick").unwrap()));
    engine.apply(Command::Play(lib.sound("menu_select").unwrap()));
    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));

    engine.apply(Command::Stop(lib.tag("board").unwrap()));
    assert!(engine.is_win_playing());
    assert!(engine.current_music().is_some());

    engine.apply(Command::Stop(lib.tag("win").unwrap()));
    let _ = render(&mut engine, SECOND / 10);
    assert!(!engine.is_win_playing());
    assert!(engine.current_music().is_some());

    engine.apply(Command::Stop(lib.tag("music").unwrap()));
    assert_eq!(engine.current_music(), None);
}
