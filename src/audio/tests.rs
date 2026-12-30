use std::sync::Arc;

use oxysol_audio::{Command, Engine, Library};
use oxysol_tui::CelebrationId;
use oxysol_tui::audio::{AudioOptions, MusicGenre, MusicGenres};
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::{AudioSettings, SoundCue, StyleInfo};

use super::*;

mod genres;
mod menu;
mod pinned;
#[cfg(feature = "audio")]
mod player;
mod samples;
mod scene;
mod status;

const RATE: u32 = 44_100;
const SECOND: usize = RATE as usize;
const REMOTE: TerminalCaps = TerminalCaps {
    color: ColorDepth::Ansi16,
    unicode: false,
    remote: true,
};

fn settings() -> AudioSettings {
    let mut options = AudioOptions::default();
    options.game_music.enabled = true;
    options.menu_music.enabled = true;
    AudioSettings {
        style: "default".to_owned(),
        audio: options,
    }
}

fn peak(samples: &[f32]) -> f32 {
    samples
        .iter()
        .fold(0.0_f32, |acc, sample| acc.max(sample.abs()))
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt()
}

fn render_engine(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    engine.fill(&mut out);
    out
}

fn configured_engine(lib: &Arc<Library>, style: &str, audio: AudioOptions, seed: u64) -> Engine {
    let mut engine = Engine::new(Arc::clone(lib), seed);
    let mix = lib.mix(&to_runner_settings(&AudioSettings {
        style: style.to_owned(),
        audio,
    }));
    engine.apply(Command::Configure(mix));
    engine
}

#[test]
fn a_remote_session_is_silent_and_says_so() {
    let mut audio = create(&REMOTE);
    audio.configure(&settings());
    audio.play(SoundCue::Celebration(CelebrationId::DrumRoll1));
    assert_eq!(audio.status(), AudioStatus::RemoteSession);
    assert!(!audio.available());
}

#[test]
fn the_style_list_offers_default_and_retro_with_their_names() {
    let styles = style_list();
    let ids: Vec<&str> = styles.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["default", "retro"]);
    assert!(styles.contains(&StyleInfo {
        id: "default".to_owned(),
        name: "Default".to_owned(),
    }));
    assert!(styles.contains(&StyleInfo {
        id: "retro".to_owned(),
        name: "Retro".to_owned(),
    }));
}

#[test]
fn a_style_without_a_name_is_listed_by_its_id() {
    assert_eq!(assets::style_info("custom", Some("")).name, "custom");
    assert_eq!(
        assets::style_info("custom", Some("name = \"Own\"\n")).name,
        "Own"
    );
    assert_eq!(assets::style_info("custom", None).name, "custom");
    assert_eq!(
        assets::style_info("custom", Some("name = [")).name,
        "custom"
    );
}

#[test]
fn every_embedded_style_loads_at_the_output_rate() {
    let lib = Library::load(assets::embedded(), RATE).expect("embedded assets load");
    assert!(lib.has_style("default"));
    assert!(lib.has_style("retro"));
}

#[test]
fn every_sound_cue_resolves_in_every_style() {
    let lib = Arc::new(step::load_library(RATE).expect("embedded assets load"));
    let mut all_cues = vec![
        SoundCue::CardPick,
        SoundCue::CardPlace,
        SoundCue::CardFlip,
        SoundCue::StockDeal,
        SoundCue::Illegal,
        SoundCue::Undo,
        SoundCue::Hint,
        SoundCue::MenuMove,
        SoundCue::MenuSelect,
        SoundCue::MenuOpen,
        SoundCue::MenuBack,
        SoundCue::MenuToggle,
        SoundCue::MenuUnavailable,
    ];
    all_cues.extend(AudioChannel::ALL.map(SoundCue::MenuStep));
    for id in CelebrationId::ALL {
        all_cues.push(SoundCue::Celebration(id));
    }

    for style in style_list() {
        assert!(lib.has_style(&style.id));
        let mut opts = settings();
        opts.style = style.id.clone();
        opts.audio.master = 100;
        opts.audio.game_music.enabled = false;
        opts.audio.menu_music.enabled = false;
        let mix = lib.mix(&to_runner_settings(&opts));

        for &cue in &all_cues {
            let resolved_id = cue_sound_id(cue);
            let key = lib
                .sound(resolved_id)
                .unwrap_or_else(|| panic!("{cue:?} has no sound `{resolved_id}`"));
            let mut engine = Engine::new(Arc::clone(&lib), 1);
            engine.apply(Command::Configure(mix));
            engine.apply(Command::Play(key));
            let out = render_engine(&mut engine, SECOND / 4);
            assert!(
                peak(&out) > 1e-4,
                "{cue:?} ({resolved_id}) was silent in style {}",
                style.id
            );
        }
    }
}

#[test]
fn failed_style_silences_all_channels_including_music() {
    let lib = Arc::new(Library::load(assets::embedded(), RATE).expect("embedded assets load"));
    let mut opts = settings();
    opts.style = "no-such-style".to_owned();
    opts.audio.master = 100;
    opts.audio.game_music.enabled = true;
    opts.audio.menu_music.enabled = true;

    let mut engine = configured_engine(&lib, "no-such-style", opts.audio, 12_345);
    engine.apply(Command::Scene(lib.tag("in-game")));
    engine.apply(Command::Play(lib.sound("card_pick").unwrap()));
    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    assert_eq!(engine.current_music(), None);
    assert!(!engine.is_win_playing());

    let out = render_engine(&mut engine, SECOND);
    assert!(out.iter().all(|sample| *sample == 0.0));
}

#[test]
fn celebration_plays_on_win_channel_with_selected_style_and_soft_shape() {
    let lib = Arc::new(Library::load(assets::embedded(), RATE).expect("embedded assets load"));
    let mut opts = AudioOptions {
        master: 100,
        ..AudioOptions::default()
    };
    opts.game_music.enabled = false;
    opts.menu_music.enabled = false;

    let def_id = cue_sound_id(SoundCue::Celebration(CelebrationId::DrumRoll1));
    let trumpets2_id = cue_sound_id(SoundCue::Celebration(CelebrationId::Trumpets2));
    assert_eq!(def_id, "drum_roll_1");
    assert_eq!(trumpets2_id, "trumpets_2");

    let mut def_eng = configured_engine(&lib, "default", opts, 1);
    def_eng.apply(Command::Play(lib.sound(def_id).unwrap()));
    let default_out = render_engine(&mut def_eng, 12 * SECOND);

    let mut ret_eng = configured_engine(&lib, "retro", opts, 1);
    ret_eng.apply(Command::Play(lib.sound(def_id).unwrap()));
    let retro_out = render_engine(&mut ret_eng, 12 * SECOND);

    assert!(peak(&default_out) > 0.01 && peak(&retro_out) > 0.01 && default_out != retro_out);

    let start_rms = rms(&default_out[..SECOND]);
    let mid_rms = rms(&default_out[6 * SECOND..7 * SECOND]);
    let end_rms = rms(&default_out[11 * SECOND..]);
    assert!(start_rms < mid_rms && end_rms < mid_rms);

    let mut disabled = opts;
    disabled.win_music.enabled = false;
    let mut silent_eng = configured_engine(&lib, "default", disabled, 1);
    silent_eng.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    assert!(
        render_engine(&mut silent_eng, SECOND)
            .iter()
            .all(|s| *s == 0.0)
    );
}

#[test]
fn settings_translation_maps_channels_genres_fades_and_scene() {
    let mut genres = MusicGenres::NONE;
    genres.set(MusicGenre::Jazz, true);
    let runner = to_runner_settings(&AudioSettings {
        style: "retro".to_owned(),
        audio: AudioOptions {
            enabled: false,
            master: 80,
            genres,
            fades_on_win: true,
            ..AudioOptions::default()
        },
    });
    assert_eq!(runner.master, 0);
    assert_eq!(runner.style, "retro");
    assert!(runner.fades_on_win);
    assert!(runner.rules["jazz"].on);
    assert!(!runner.rules["calm"].on);
    assert!(!runner.rules.contains_key("retro"));

    let no_fade = to_runner_settings(&AudioSettings {
        style: "default".to_owned(),
        audio: AudioOptions {
            fades_on_win: false,
            ..AudioOptions::default()
        },
    });
    assert!(!no_fade.fades_on_win);

    for has_main_menu in [false, true] {
        assert_eq!(desired_scene(false, false, has_main_menu), None);
        assert_eq!(desired_scene(true, false, has_main_menu), Some("in-game"));
        assert_eq!(desired_scene(true, true, has_main_menu), Some("in-game"));
    }
    assert_eq!(desired_scene(false, true, false), Some("in-game"));
    assert_eq!(desired_scene(false, true, true), Some("main-menu"));
    assert_eq!(channel_tag(AudioChannel::GameMusic), "in-game");
    assert_eq!(channel_tag(AudioChannel::MenuMusic), "main-menu");
    assert_eq!(channel_tag(AudioChannel::WinMusic), "win");
    assert_eq!(channel_tag(AudioChannel::Effects), "effect");
    assert_eq!(runner.rules["interface"].level, INTERFACE_LEVEL);
    assert_eq!(runner.equalizer, [0; 5]);

    let custom = to_runner_settings(&AudioSettings {
        style: "default".to_owned(),
        audio: AudioOptions {
            equalizer: oxysol_tui::audio::EqualizerOptions {
                preset: oxysol_tui::audio::EqualizerPreset::Custom,
                bands: [4, -2, 0, 3, -5],
            },
            ..AudioOptions::default()
        },
    });
    assert_eq!(custom.equalizer, [4, -2, 0, 3, -5]);

    let bass = to_runner_settings(&AudioSettings {
        style: "default".to_owned(),
        audio: AudioOptions {
            equalizer: oxysol_tui::audio::EqualizerOptions {
                preset: oxysol_tui::audio::EqualizerPreset::Bass,
                bands: [0; 5],
            },
            ..AudioOptions::default()
        },
    });
    assert_eq!(bass.equalizer, [6, 3, 0, -1, -2]);
}

#[test]
fn nothing_clips_with_every_level_at_100() {
    let lib = Arc::new(step::load_library(RATE).expect("embedded assets load"));
    let all_full = AudioOptions {
        enabled: true,
        master: 100,
        game_music: oxysol_tui::audio::ChannelSettings::FULL,
        menu_music: oxysol_tui::audio::ChannelSettings::FULL,
        win_music: oxysol_tui::audio::ChannelSettings::FULL,
        effects: oxysol_tui::audio::ChannelSettings::FULL,
        genres: MusicGenres::ALL,
        fades_on_win: false,
        ..AudioOptions::default()
    };
    for style in style_list() {
        for (scene, win_id) in [
            ("in-game", "trumpets_1"),
            ("in-game", "drum_roll_1"),
            ("main-menu", "trumpets_2"),
        ] {
            let mut engine = configured_engine(&lib, &style.id, all_full, 1);
            engine.apply(Command::Scene(lib.tag(scene)));
            engine.apply(Command::Play(lib.sound(win_id).unwrap()));
            for cue in [
                SoundCue::CardPlace,
                SoundCue::CardPick,
                SoundCue::Illegal,
                SoundCue::MenuSelect,
                SoundCue::Hint,
                SoundCue::Undo,
                SoundCue::StockDeal,
                SoundCue::CardFlip,
            ] {
                engine.apply(Command::Play(lib.sound(cue_sound_id(cue)).unwrap()));
            }
            let out = render_engine(&mut engine, 6 * SECOND);
            assert!(
                out.iter().all(|s| s.is_finite() && s.abs() < 1.0),
                "clipping in {} / {scene} / {win_id}: peak={}",
                style.id,
                peak(&out)
            );
            assert!(peak(&out) > 0.1);
        }
    }
}

#[test]
fn menu_cues_stay_quieter_than_board_cues_at_full_effects_level() {
    let lib = Arc::new(step::load_library(RATE).expect("embedded assets load"));
    let opts = AudioOptions {
        enabled: true,
        master: 100,
        game_music: oxysol_tui::audio::ChannelSettings {
            enabled: false,
            level: 100,
        },
        menu_music: oxysol_tui::audio::ChannelSettings {
            enabled: false,
            level: 100,
        },
        win_music: oxysol_tui::audio::ChannelSettings {
            enabled: false,
            level: 100,
        },
        effects: oxysol_tui::audio::ChannelSettings::FULL,
        ..AudioOptions::default()
    };
    for style in style_list() {
        let mut board = configured_engine(&lib, &style.id, opts, 1);
        board.apply(Command::Play(lib.sound("card_place").unwrap()));
        let board_out = render_engine(&mut board, SECOND / 2);

        let mut menu = configured_engine(&lib, &style.id, opts, 1);
        menu.apply(Command::Play(lib.sound("menu_select").unwrap()));
        let menu_out = render_engine(&mut menu, SECOND / 2);

        assert!(
            peak(&menu_out) < peak(&board_out),
            "style {}: menu peak {} >= board peak {}",
            style.id,
            peak(&menu_out),
            peak(&board_out)
        );
        assert!(
            rms(&menu_out) < rms(&board_out),
            "style {}: menu rms {} >= board rms {}",
            style.id,
            rms(&menu_out),
            rms(&board_out)
        );
    }
}

#[cfg(not(feature = "audio"))]
#[test]
fn without_the_feature_sound_is_not_built() {
    let local = TerminalCaps {
        remote: false,
        ..REMOTE
    };
    let mut audio = create(&local);
    audio.configure(&settings());
    audio.play(SoundCue::Celebration(CelebrationId::DrumRoll1));
    assert_eq!(audio.status(), AudioStatus::NotBuilt);
    assert!(!audio.available());
}

#[cfg(not(feature = "audio"))]
#[test]
fn remote_is_reported_before_not_built() {
    assert_eq!(create(&REMOTE).status(), AudioStatus::RemoteSession);
}
