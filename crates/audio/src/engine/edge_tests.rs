use std::sync::Arc;

use super::*;
use crate::settings::Settings;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const SECOND: usize = RATE as usize;

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    engine.fill(&mut out);
    out
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |acc, s| acc.max(s.abs()))
}

fn channel_peak(lib: &Arc<Library>, tag: &str, level: u8) -> f32 {
    let mut engine = Engine::new(Arc::clone(lib), 1);
    let music_on = tag == "music";
    let settings = settings_with(
        "default",
        100,
        true,
        &[("music", music_on, 100), (tag, true, level)],
    );
    engine.apply(Command::Configure(lib.mix(&settings)));
    match tag {
        "music" => engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap()))),
        "board" => engine.apply(Command::Play(lib.sound("card_pick").unwrap())),
        "win" => engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap())),
        _ => engine.apply(Command::Play(lib.sound("menu_select").unwrap())),
    }
    peak(&render(&mut engine, SECOND / 4))
}

#[test]
fn every_channel_level_scales_its_sound() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    for tag in ["music", "board", "win", "interface"] {
        let full = channel_peak(&lib, tag, 100);
        let half = channel_peak(&lib, tag, 50);
        assert!(full > 0.05, "{tag} full peak {full}");
        assert!(half > 0.0, "{tag} half peak {half}");
        assert!(half < full, "{tag} half {half} vs full {full}");
    }
}

#[test]
fn switching_a_channel_off_stops_only_that_channel() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();

    for stopped in ["music", "board", "win", "interface"] {
        let mut engine = Engine::new(Arc::clone(&lib), 1);
        engine.apply(Command::Configure(lib.mix(&Settings::default())));
        engine.apply(Command::Scene(Some(in_game)));
        engine.apply(Command::Play(lib.sound("card_pick").unwrap()));
        engine.apply(Command::Play(lib.sound("menu_select").unwrap()));
        engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));

        let off = settings_with("default", 100, false, &[(stopped, false, 100)]);
        engine.apply(Command::Configure(lib.mix(&off)));
        let _ = render(&mut engine, 256);

        assert_eq!(engine.current_music().is_none(), stopped == "music");
        assert_eq!(!engine.is_win_playing(), stopped == "win");
        assert_eq!(engine.effects[0].synth.is_finished(), stopped == "board");
        assert_eq!(
            engine.effects[1].synth.is_finished(),
            stopped == "interface"
        );
    }
}

#[test]
fn cues_switched_off_stay_silent() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));

    for (tag, cue_id) in [
        ("board", "card_pick"),
        ("interface", "menu_select"),
        ("win", "drum_roll_1"),
    ] {
        let mut engine = Engine::new(Arc::clone(&lib), 1);
        let settings = settings_with("default", 100, true, &[(tag, false, 100)]);
        engine.apply(Command::Configure(lib.mix(&settings)));
        engine.apply(Command::Play(lib.sound(cue_id).unwrap()));
        let out = render(&mut engine, SECOND / 4);
        assert!(out.iter().all(|s| *s == 0.0), "{tag} was not silent");
    }
}

#[test]
fn running_effect_keeps_its_own_entry_across_style_change() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 1);

    engine.apply(Command::Configure(lib.mix(&Settings::default())));
    engine.apply(Command::Play(lib.sound("menu_select").unwrap()));
    assert!(!engine.effects[0].synth.is_finished());

    let retro = settings_with("retro", 100, true, &[]);
    engine.apply(Command::Configure(lib.mix(&retro)));
    assert!(!engine.effects[0].synth.is_finished());

    engine.apply(Command::Stop(lib.tag("interface").unwrap()));
    let _ = render(&mut engine, 256);
    assert!(engine.effects[0].synth.is_finished());
}

#[test]
fn empty_and_odd_length_buffers() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 1);
    engine.apply(Command::Configure(lib.mix(&Settings::default())));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));

    engine.fill(&mut []);
    for len in [1usize, 7, 13, 63, 65, 513] {
        let out = render(&mut engine, len);
        assert_eq!(out.len(), len);
        assert!(out.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }
}

#[test]
fn fade_setting_second_win_and_scene_change_during_a_win() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();
    let main_menu = lib.tag("main-menu").unwrap();
    let only_jazz = &[
        ("calm", false, 100),
        ("pop", false, 100),
        ("electro", false, 100),
    ];

    let mut engine = Engine::new(Arc::clone(&lib), 55);
    engine.apply(Command::Configure(
        lib.mix(&settings_with("default", 100, true, only_jazz)),
    ));
    engine.apply(Command::Scene(Some(in_game)));
    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    let _ = render(&mut engine, SECOND / 8);
    assert!(engine.music_fade < 0.05);

    engine.apply(Command::Configure(
        lib.mix(&settings_with("default", 100, false, only_jazz)),
    ));
    let _ = render(&mut engine, SECOND / 6);
    assert_eq!(engine.music_fade, 1.0);

    engine.apply(Command::Play(lib.sound("trumpets_1").unwrap()));
    engine.apply(Command::Configure(
        lib.mix(&settings_with("default", 100, true, only_jazz)),
    ));
    let _ = render(&mut engine, SECOND / 8);
    assert!(engine.is_win_playing());
    assert!(engine.music_fade < 0.05);

    engine.apply(Command::Scene(Some(main_menu)));
    assert!(matches!(engine.current_music(), Some("menu_1" | "menu_2")));
    assert!(engine.music_fade < 0.05);
    while engine.is_win_playing() {
        let _ = render(&mut engine, INTERNAL_BLOCK);
    }
    let _ = render(&mut engine, SECOND / 5);
    assert_eq!(engine.music_fade, 1.0);
}

#[test]
fn disabling_current_genre_switches_piece_and_master_zero_is_silent() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 42);
    engine.apply(Command::Configure(lib.mix(&Settings::default())));
    engine.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));

    let first_piece = engine.current_music().expect("piece playing").to_owned();
    let playing_genre = match first_piece.as_str() {
        "jazz_1" => "jazz",
        "calm_1" => "calm",
        "pop_1" => "pop",
        _ => "electro",
    };
    engine.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        100,
        true,
        &[(playing_genre, false, 100)],
    ))));
    assert_ne!(engine.current_music().unwrap(), first_piece);

    engine.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        0,
        true,
        &[],
    ))));
    let _ = render(&mut engine, 1024);
    assert!(render(&mut engine, SECOND / 8).iter().all(|s| *s == 0.0));

    engine.apply(Command::Configure(lib.mix(&settings_with(
        "missing",
        100,
        true,
        &[],
    ))));
    assert_eq!(engine.current_music(), None);
}

#[test]
fn master_scales_clamps_to_100_and_cues_with_music_stay_in_unit_range() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));

    let full = channel_peak(&lib, "board", 100);
    let mut half_eng = Engine::new(Arc::clone(&lib), 1);
    half_eng.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        50,
        true,
        &[("music", false, 100)],
    ))));
    half_eng.apply(Command::Play(lib.sound("card_pick").unwrap()));
    let half = peak(&render(&mut half_eng, SECOND / 4));
    assert!(half > 0.0 && half < full);

    let mut clamped = Engine::new(Arc::clone(&lib), 1);
    clamped.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        u8::MAX,
        true,
        &[("music", false, 100), ("board", true, u8::MAX)],
    ))));
    clamped.apply(Command::Play(lib.sound("card_pick").unwrap()));
    let clamped_out = render(&mut clamped, SECOND / 4);

    let mut normal = Engine::new(Arc::clone(&lib), 1);
    normal.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("music", false, 100), ("board", true, 100)],
    ))));
    normal.apply(Command::Play(lib.sound("card_pick").unwrap()));
    let normal_out = render(&mut normal, SECOND / 4);
    assert_eq!(clamped_out, normal_out);

    let mut overloaded = Engine::new(Arc::clone(&lib), 3);
    overloaded.apply(Command::Configure(lib.mix(&Settings::default())));
    overloaded.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));
    for _ in 0..(EFFECT_VOICES + 3) {
        overloaded.apply(Command::Play(lib.sound("card_pick").unwrap()));
    }
    let out = render(&mut overloaded, SECOND);
    assert!(out.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    assert!(peak(&out) > 0.05);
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

#[test]
fn playlist_state_handover_preserves_rng_and_avoids_immediate_repeat() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();
    let mix = lib.mix(&Settings::default());

    for seed in 0..10u64 {
        let mut first = Engine::new(Arc::clone(&lib), seed);
        first.apply(Command::Configure(mix));
        first.apply(Command::Scene(Some(in_game)));
        let piece_1 = first.current_music().unwrap().to_owned();
        let saved = first.playlist_state();

        let mut second = Engine::with_playlist_state(Arc::clone(&lib), saved);
        second.apply(Command::Configure(mix));
        second.apply(Command::Scene(Some(in_game)));
        let piece_2 = second.current_music().unwrap().to_owned();
        assert_ne!(piece_1, piece_2, "seed {seed} repeated across handover");
    }
}

#[test]
fn is_silent_treats_zero_level_music_as_idle_but_keeps_win_faded_music_active() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();

    let mut level_zero = Engine::new(Arc::clone(&lib), 1);
    level_zero.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("music", true, 0)],
    ))));
    level_zero.apply(Command::Scene(Some(in_game)));
    assert!(level_zero.current_music().is_some());
    assert!(level_zero.is_silent());

    let mut fade_to_zero = Engine::new(Arc::clone(&lib), 1);
    fade_to_zero.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("music", true, 60)],
    ))));
    fade_to_zero.apply(Command::Scene(Some(in_game)));
    assert!(!fade_to_zero.is_silent());
    fade_to_zero.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("music", true, 0)],
    ))));
    let _ = render(&mut fade_to_zero, SECOND / 20);
    assert!(fade_to_zero.is_silent());

    let mut win_fade = Engine::new(Arc::clone(&lib), 1);
    win_fade.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("music", true, 80)],
    ))));
    win_fade.apply(Command::Scene(Some(in_game)));
    let _ = render(&mut win_fade, 512);
    win_fade.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    for _ in 0..80 {
        let _ = render(&mut win_fade, 512);
        assert!(!win_fade.is_silent());
    }
}
