use std::sync::Arc;

use super::*;
use crate::settings::Settings;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const SECOND: usize = RATE as usize;
const CLICK_LIMIT: f32 = 0.03;

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    engine.fill(&mut out);
    out
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |acc, s| acc.max(s.abs()))
}

fn max_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

fn seam_step(prev: &[f32], next: &[f32]) -> f32 {
    (next[0] - prev[prev.len() - 1]).abs().max(max_step(next))
}

#[test]
fn switching_piece_and_channel_off_fade_without_clicks() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 1);
    let in_game = lib.tag("in-game").unwrap();

    engine.apply(Command::Configure(lib.mix(&Settings::default())));
    engine.apply(Command::Scene(Some(in_game)));
    let first = render(&mut engine, 4096);
    assert!(max_step(&first) <= CLICK_LIMIT);

    let active_genre = match engine.current_music() {
        Some("jazz_001") => "jazz",
        Some("calm_001") => "calm",
        Some("pop_001") => "pop",
        _ => "electro",
    };
    let switched_settings = settings_with("default", 100, true, &[(active_genre, false, 100)]);
    engine.apply(Command::Configure(lib.mix(&switched_settings)));
    let switched = render(&mut engine, 4096);
    assert!(seam_step(&first, &switched) <= CLICK_LIMIT);

    let music_off = settings_with("default", 100, true, &[("music", false, 100)]);
    engine.apply(Command::Configure(lib.mix(&music_off)));
    let stopped = render(&mut engine, 4096);
    assert!(seam_step(&switched, &stopped) <= CLICK_LIMIT);
    assert!(stopped[512..].iter().all(|s| *s == 0.0));
}

#[test]
fn stealing_a_cue_voice_and_stopping_game_channel_fade_without_clicks() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 1);
    engine.apply(Command::Configure(lib.mix(&Settings::default())));

    let pick = lib.sound("card_pick").unwrap();
    let mut prev_last = 0.0f32;
    for _ in 0..(EFFECT_VOICES + 2) {
        engine.apply(Command::Play(pick));
        let part = render(&mut engine, 1024);
        let step = (part[0] - prev_last).abs().max(max_step(&part));
        assert!(step <= CLICK_LIMIT, "cue steal step {step}");
        prev_last = part[part.len() - 1];
    }

    let before_stop = render(&mut engine, 512);
    let board_off = settings_with("default", 100, true, &[("board", false, 100)]);
    engine.apply(Command::Configure(lib.mix(&board_off)));
    let after_stop = render(&mut engine, 2048);
    assert!(seam_step(&before_stop, &after_stop) <= CLICK_LIMIT);
    assert!(after_stop[512..].iter().all(|s| *s == 0.0));
}

#[test]
fn stop_win_scene_none_and_gain_ramps_fade_without_clicks() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 3);
    let in_game = lib.tag("in-game").unwrap();
    let win_tag = lib.tag("win").unwrap();

    let no_fade = settings_with(
        "default",
        100,
        false,
        &[("calm", false, 100), ("pop", false, 100)],
    );
    engine.apply(Command::Configure(lib.mix(&no_fade)));
    engine.apply(Command::Scene(Some(in_game)));
    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));

    let before_win_stop = render(&mut engine, 2048);
    engine.apply(Command::Stop(win_tag));
    let after_win_stop = render(&mut engine, 2048);
    assert!(seam_step(&before_win_stop, &after_win_stop) <= CLICK_LIMIT);

    let level_down = settings_with(
        "default",
        30,
        false,
        &[
            ("calm", false, 100),
            ("pop", false, 100),
            ("music", true, 25),
        ],
    );
    engine.apply(Command::Configure(lib.mix(&level_down)));
    let ramped = render(&mut engine, 2048);
    assert!(seam_step(&after_win_stop, &ramped) <= CLICK_LIMIT);

    engine.apply(Command::Scene(None));
    let after_scene_none = render(&mut engine, 2048);
    assert!(seam_step(&ramped, &after_scene_none) <= CLICK_LIMIT);
    assert!(after_scene_none[512..].iter().all(|s| *s == 0.0));
}

#[test]
fn win_fades_music_out_holds_position_and_resumes_after_win() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let settings = settings_with(
        "default",
        100,
        true,
        &[
            ("calm", false, 100),
            ("pop", false, 100),
            ("electro", false, 100),
        ],
    );
    let in_game = lib.tag("in-game").unwrap();

    let mut reference = Engine::new(Arc::clone(&lib), 55);
    reference.apply(Command::Configure(lib.mix(&settings)));
    reference.apply(Command::Scene(Some(in_game)));
    let ref_samples = render(&mut reference, 3 * SECOND);

    let mut engine = Engine::new(Arc::clone(&lib), 55);
    engine.apply(Command::Configure(lib.mix(&settings)));
    engine.apply(Command::Scene(Some(in_game)));
    let pre = 10_240;
    let _ = render(&mut engine, pre);

    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    let mut win_elapsed = 0usize;
    while engine.is_win_playing() {
        let _ = render(&mut engine, INTERNAL_BLOCK);
        win_elapsed += INTERNAL_BLOCK;
    }
    assert!(win_elapsed > 10_000);

    let fade_in_wait = 6_400;
    let _ = render(&mut engine, fade_in_wait);
    let compare_len = 8_192;
    let resumed = render(&mut engine, compare_len);
    assert!(peak(&resumed) > 0.01);

    let fade_out_samples = (WIN_FADE_OUT_SECONDS * RATE as f32).ceil() as usize;
    let search_end = pre + fade_out_samples + fade_in_wait + 256;
    let matched_offset =
        (pre..search_end).find(|&start| ref_samples[start..start + compare_len] == resumed[..]);
    assert!(
        matched_offset.is_some(),
        "resumed music did not match uninterrupted reference from held position"
    );
}

#[test]
fn win_with_fades_off_and_win_at_level_zero_keep_music_uninterrupted() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();

    let fades_off = settings_with(
        "default",
        100,
        false,
        &[
            ("calm", false, 100),
            ("pop", false, 100),
            ("electro", false, 100),
        ],
    );
    let mut ref_eng = Engine::new(Arc::clone(&lib), 55);
    ref_eng.apply(Command::Configure(lib.mix(&fades_off)));
    ref_eng.apply(Command::Scene(Some(in_game)));
    let ref_all = render(&mut ref_eng, SECOND);

    let mut silent_win_eng = Engine::new(Arc::clone(&lib), 55);
    let level_zero_win = settings_with(
        "default",
        100,
        true,
        &[
            ("calm", false, 100),
            ("pop", false, 100),
            ("electro", false, 100),
            ("win", true, 0),
        ],
    );
    silent_win_eng.apply(Command::Configure(lib.mix(&level_zero_win)));
    silent_win_eng.apply(Command::Scene(Some(in_game)));
    let part1 = render(&mut silent_win_eng, SECOND / 4);
    silent_win_eng.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    assert!(silent_win_eng.is_win_playing());
    let part2 = render(&mut silent_win_eng, SECOND - SECOND / 4);
    assert_eq!(part1, &ref_all[..SECOND / 4]);
    assert_eq!(part2, &ref_all[SECOND / 4..]);
}

#[test]
fn changing_music_piece_mid_fade_keeps_fade_smooth() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();
    let start_settings = settings_with(
        "default",
        100,
        true,
        &[("pop", false, 100), ("electro", false, 100)],
    );
    let mut engine = Engine::new(Arc::clone(&lib), 1);
    engine.apply(Command::Configure(lib.mix(&start_settings)));
    engine.apply(Command::Scene(Some(in_game)));

    let before = render(&mut engine, 4096);
    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    let mid_fade = render(&mut engine, 1024);

    let drop_cur = match engine.current_music() {
        Some("jazz_001") => "jazz",
        _ => "calm",
    };
    let next_settings = settings_with(
        "default",
        100,
        true,
        &[
            (drop_cur, false, 100),
            ("pop", false, 100),
            ("electro", false, 100),
        ],
    );
    engine.apply(Command::Configure(lib.mix(&next_settings)));
    let after = render(&mut engine, 2048);
    assert!(seam_step(&before, &mid_fade) <= CLICK_LIMIT);
    assert!(seam_step(&mid_fade, &after) <= CLICK_LIMIT);
}

#[test]
fn buffer_sizes_produce_consistent_output() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();
    let settings = settings_with(
        "default",
        100,
        true,
        &[
            ("calm", false, 100),
            ("pop", false, 100),
            ("electro", false, 100),
        ],
    );
    let total = 32_768;

    let run_with_chunk = |chunk: usize| {
        let mut engine = Engine::new(Arc::clone(&lib), 12);
        engine.apply(Command::Configure(lib.mix(&settings)));
        engine.apply(Command::Scene(Some(in_game)));
        let mut out = Vec::with_capacity(total);
        let mut buf = vec![0.0; chunk];
        while out.len() < total {
            let take = chunk.min(total - out.len());
            if out.len() == 4096 {
                engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
            }
            engine.fill(&mut buf[..take]);
            out.extend_from_slice(&buf[..take]);
        }
        out
    };

    let by_64 = run_with_chunk(64);
    assert_eq!(by_64, run_with_chunk(256));
    assert_eq!(by_64, run_with_chunk(512));
    assert_eq!(by_64, run_with_chunk(2048));

    let by_7 = run_with_chunk(7);
    let by_513 = run_with_chunk(513);
    assert!(max_step(&by_7) <= CLICK_LIMIT);
    assert!(max_step(&by_513) <= CLICK_LIMIT);
    assert!(peak(&by_7) > 0.05);
    assert!(peak(&by_513) > 0.05);
}
