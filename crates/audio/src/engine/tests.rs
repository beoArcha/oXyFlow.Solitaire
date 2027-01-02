use std::sync::Arc;

use super::*;
use crate::library::{Assets, FileAsset, StyleAsset};
use crate::settings::Settings;
use crate::test_support::{RATE, TestBundle, kit_toml, load_bundle, note_midi, settings_with};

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
    let mut block = [0.0; INTERNAL_BLOCK];
    while order.len() < count {
        let current = engine.current_music().expect("music playing").to_owned();
        order.push(current);
        let mut quiet_streak = 0usize;
        let mut saw_sound = false;
        loop {
            engine.fill(&mut block);
            if peak(&block) > 0.001 {
                saw_sound = true;
                quiet_streak = 0;
            } else if saw_sound {
                quiet_streak += INTERNAL_BLOCK;
            }
            if engine.current_music() != Some(order.last().unwrap().as_str())
                || quiet_streak > SECOND / 4
            {
                break;
            }
        }
    }
    order
}

#[test]
fn playlist_order_is_deterministic_by_seed_and_never_repeats_immediately() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let three_pieces = settings_with("default", 100, true, &[("jazz", false, 100)]);

    let first = collect_playlist_order(&lib, 42_001, &three_pieces, 10);
    let second = collect_playlist_order(&lib, 42_001, &three_pieces, 10);
    let other = collect_playlist_order(&lib, 42_002, &three_pieces, 10);

    assert_eq!(first, second);
    assert_ne!(first, other);
    for pair in first.windows(2) {
        assert_ne!(pair[0], pair[1], "immediate repeat in {first:?}");
    }
}

#[test]
fn no_immediate_repeat_across_scene_none_menu_and_music_off_over_several_seeds() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();
    let main_menu = lib.tag("main-menu").unwrap();
    let on_mix = lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("jazz", false, 100)],
    ));
    let off_mix = lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("music", false, 100)],
    ));

    for seed in 0..10u64 {
        let mut engine = Engine::new(Arc::clone(&lib), seed);
        engine.apply(Command::Configure(on_mix));
        engine.apply(Command::Scene(Some(in_game)));
        let first_game = engine.current_music().unwrap().to_owned();

        engine.apply(Command::Scene(None));
        assert_eq!(engine.current_music(), None);
        engine.apply(Command::Scene(Some(in_game)));
        let after_none = engine.current_music().unwrap().to_owned();
        assert_ne!(
            after_none, first_game,
            "seed {seed} repeated after Scene(None)"
        );

        engine.apply(Command::Scene(Some(main_menu)));
        let first_menu = engine.current_music().unwrap().to_owned();
        engine.apply(Command::Scene(Some(in_game)));
        let after_menu = engine.current_music().unwrap().to_owned();
        assert_ne!(
            after_menu, after_none,
            "seed {seed} repeated across main-menu"
        );

        engine.apply(Command::Scene(Some(main_menu)));
        let second_menu = engine.current_music().unwrap().to_owned();
        assert_ne!(
            second_menu, first_menu,
            "seed {seed} repeated main-menu piece"
        );

        engine.apply(Command::Scene(Some(in_game)));
        let third_game = engine.current_music().unwrap().to_owned();
        engine.apply(Command::Configure(off_mix));
        assert_eq!(engine.current_music(), None);
        engine.apply(Command::Configure(on_mix));
        let after_off = engine.current_music().unwrap().to_owned();
        assert_ne!(
            after_off, third_game,
            "seed {seed} repeated after music off/on"
        );
    }
}

#[test]
fn single_allowed_piece_repeats_and_empty_playlist_is_silent() {
    let bundle = TestBundle::new();
    let short = note_midi(55, 120);
    let styles = bundle.styles();
    let files = [FileAsset {
        path: "music/short.mid",
        bytes: &short,
    }];
    let single_lib = Arc::new(
        Library::load(
            &Assets {
                manifest: concat!(
                    "version = 1\n",
                    "[[sound]]\nid = \"short_1\"\nkind = \"music\"\ntitle = \"S\"\n",
                    "tags = [\"in-game\", \"calm\"]\nfile = \"music/short.mid\"\n",
                ),
                styles: &styles,
                files: &files,
            },
            RATE,
        )
        .unwrap(),
    );
    let mut engine = Engine::new(Arc::clone(&single_lib), 9);
    engine.apply(Command::Configure(single_lib.mix(&Settings::default())));
    engine.apply(Command::Scene(Some(single_lib.tag("in-game").unwrap())));
    assert_eq!(engine.current_music(), Some("short_1"));
    let out = render(&mut engine, SECOND / 2);
    assert_eq!(engine.current_music(), Some("short_1"));
    assert!(peak(&out[..SECOND / 8]) > 0.01);
    assert!(peak(&out[SECOND / 4..SECOND / 2]) > 0.01);

    let none = settings_with("default", 100, true, &[("music", false, 100)]);
    let full_lib = Arc::new(load_bundle(&bundle));
    let mut silent = Engine::new(Arc::clone(&full_lib), 9);
    silent.apply(Command::Configure(full_lib.mix(&none)));
    silent.apply(Command::Scene(Some(full_lib.tag("in-game").unwrap())));
    assert_eq!(silent.current_music(), None);
    assert!(render(&mut silent, SECOND / 2).iter().all(|s| *s == 0.0));
}

#[test]
fn scenes_switch_between_in_game_main_menu_and_silent() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let mut engine = Engine::new(Arc::clone(&lib), 7);
    engine.apply(Command::Configure(lib.mix(&Settings::default())));

    assert_eq!(engine.current_music(), None);
    assert!(render(&mut engine, SECOND / 4).iter().all(|s| *s == 0.0));

    let in_game = lib.tag("in-game").unwrap();
    let main_menu = lib.tag("main-menu").unwrap();

    engine.apply(Command::Scene(Some(in_game)));
    assert!(matches!(
        engine.current_music(),
        Some("jazz_001" | "calm_001" | "pop_001" | "electro_001")
    ));
    assert!(peak(&render(&mut engine, SECOND / 4)) > 0.01);

    engine.apply(Command::Scene(Some(main_menu)));
    assert!(matches!(
        engine.current_music(),
        Some("menu_001" | "menu_002")
    ));
    assert!(peak(&render(&mut engine, SECOND / 4)) > 0.01);

    engine.apply(Command::Scene(None));
    assert_eq!(engine.current_music(), None);
    let stopped = render(&mut engine, SECOND / 4);
    assert!(stopped[SECOND / 10..].iter().all(|s| *s == 0.0));
}

#[test]
fn style_change_keeps_piece_and_exact_sample_position() {
    let bundle = TestBundle::new();
    let identical_a = kit_toml(Some("A"), "");
    let identical_b = kit_toml(Some("B"), "");
    let styles = [
        StyleAsset {
            id: "default",
            toml: &identical_a,
        },
        StyleAsset {
            id: "retro",
            toml: &identical_b,
        },
    ];
    let files = bundle.files();
    let identical_lib = Arc::new(
        Library::load(
            &Assets {
                manifest: crate::test_support::sample_manifest(),
                styles: &styles,
                files: &files,
            },
            RATE,
        )
        .unwrap(),
    );

    let only_jazz = &[
        ("calm", false, 100),
        ("pop", false, 100),
        ("electro", false, 100),
    ];
    let set_a = settings_with("default", 100, true, only_jazz);
    let set_b = settings_with("retro", 100, true, only_jazz);
    let in_game = identical_lib.tag("in-game").unwrap();

    let mut reference = Engine::new(Arc::clone(&identical_lib), 123);
    reference.apply(Command::Configure(identical_lib.mix(&set_a)));
    reference.apply(Command::Scene(Some(in_game)));
    let ref_all = render(&mut reference, SECOND);

    let mut switched = Engine::new(Arc::clone(&identical_lib), 123);
    switched.apply(Command::Configure(identical_lib.mix(&set_a)));
    switched.apply(Command::Scene(Some(in_game)));
    let part1 = render(&mut switched, SECOND / 2);
    switched.apply(Command::Configure(identical_lib.mix(&set_b)));
    assert_eq!(switched.current_music(), Some("jazz_001"));
    let part2 = render(&mut switched, SECOND - SECOND / 2);
    assert_eq!(part1, &ref_all[..SECOND / 2]);
    assert_eq!(part2, &ref_all[SECOND / 2..]);

    let lib = Arc::new(load_bundle(&bundle));
    let def = settings_with("default", 100, true, only_jazz);
    let ret = settings_with("retro", 100, true, only_jazz);
    let mut timbre_ref = Engine::new(Arc::clone(&lib), 123);
    timbre_ref.apply(Command::Configure(lib.mix(&def)));
    timbre_ref.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));
    let _ = render(&mut timbre_ref, SECOND / 4);
    let ref_next = render(&mut timbre_ref, SECOND / 2);

    let mut timbre_sw = Engine::new(Arc::clone(&lib), 123);
    timbre_sw.apply(Command::Configure(lib.mix(&def)));
    timbre_sw.apply(Command::Scene(Some(lib.tag("in-game").unwrap())));
    let _ = render(&mut timbre_sw, SECOND / 4);
    timbre_sw.apply(Command::Configure(lib.mix(&ret)));
    assert_eq!(timbre_sw.current_music(), Some("jazz_001"));
    let ret_next = render(&mut timbre_sw, SECOND / 2);
    assert_ne!(ref_next, ret_next);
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
        let _ = render(&mut engine, INTERNAL_BLOCK);
        assert!(engine.is_win_playing());
    }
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
