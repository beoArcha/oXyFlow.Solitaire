use std::sync::Arc;

use oxysol_audio::{Command, Engine, Library};
use oxysol_tui::CelebrationId;
use oxysol_tui::audio::{AudioOptions, MusicGenre, MusicGenres, MusicPlace};
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::{AudioSettings, SoundCue, StyleInfo};

use super::*;

mod pinned;

const RATE: u32 = 44_100;
const SECOND: usize = RATE as usize;
const REMOTE: TerminalCaps = TerminalCaps {
    color: ColorDepth::Ansi16,
    unicode: false,
    remote: true,
};

fn settings() -> AudioSettings {
    let mut options = AudioOptions::default();
    options.music.enabled = true;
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
    audio.play(SoundCue::Celebration(CelebrationId::Fireworks1));
    assert_eq!(audio.status(), AudioStatus::RemoteSession);
    assert!(!audio.available());
}

#[cfg(feature = "audio")]
#[test]
fn a_failing_device_is_silent_and_reports_no_device() {
    use oxysol_audio::PlayerError;
    use oxysol_audio::player::device::{
        AudioOpener, AudioStream, ErrorCallback, RenderCallback, StreamOpError,
    };

    struct DummyStream;
    impl AudioStream for DummyStream {
        fn play(&self) -> Result<(), StreamOpError> {
            Ok(())
        }
        fn pause(&self) -> Result<(), StreamOpError> {
            Ok(())
        }
    }

    struct FailingOpener;
    impl AudioOpener for FailingOpener {
        type Stream = DummyStream;
        fn open(
            &mut self,
            _prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
            _on_error: ErrorCallback,
        ) -> Result<(u32, Self::Stream), PlayerError> {
            Err(PlayerError::NoDevice)
        }
    }

    let mut audio = with_opener(FailingOpener, 42);
    audio.set_in_game(true);
    audio.configure(&settings());
    audio.play(SoundCue::Celebration(CelebrationId::Fireworks1));
    assert_eq!(audio.status(), AudioStatus::NoDevice);
    assert!(!audio.available());
}

#[test]
fn the_device_reasons_are_checked_in_order() {
    assert_eq!(device_status(false, false), AudioStatus::NoDevice);
    assert_eq!(device_status(false, true), AudioStatus::NoDevice);
    assert_eq!(device_status(true, false), AudioStatus::StyleFailed);
    assert_eq!(device_status(true, true), AudioStatus::Ready);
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
    let lib = Arc::new(Library::load(assets::embedded(), RATE).expect("embedded assets load"));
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
    ];
    for id in CelebrationId::ALL {
        all_cues.push(SoundCue::Celebration(id));
    }

    for style in style_list() {
        assert!(lib.has_style(&style.id));
        let mut opts = settings();
        opts.style = style.id.clone();
        opts.audio.master = 100;
        opts.audio.music.enabled = false;
        let mix = lib.mix(&to_runner_settings(&opts));

        for &cue in &all_cues {
            let resolved_id = cue_sound_id(cue, |name| lib.sound(name).is_some());
            assert!(
                lib.resolves(resolved_id, &style.id),
                "{cue:?} -> {resolved_id} did not resolve in style {}",
                style.id
            );

            let mut engine = Engine::new(Arc::clone(&lib), 1);
            engine.apply(Command::Configure(mix));
            engine.apply(Command::Play(lib.sound(resolved_id).unwrap()));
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
    opts.audio.music.enabled = true;
    opts.audio.music_place = MusicPlace::Everywhere;

    let mut engine = configured_engine(&lib, "no-such-style", opts.audio, 12_345);
    engine.apply(Command::Scene(lib.tag("in-game")));
    engine.apply(Command::Play(lib.sound("card_pick").unwrap()));
    engine.apply(Command::Play(lib.sound("fireworks_1").unwrap()));
    assert_eq!(engine.current_music(), None);
    assert!(!engine.is_win_playing());

    let out = render_engine(&mut engine, SECOND);
    assert!(out.iter().all(|sample| *sample == 0.0));
}

#[test]
fn celebration_plays_on_win_channel_with_selected_style_fallback_and_soft_shape() {
    let lib = Arc::new(Library::load(assets::embedded(), RATE).expect("embedded assets load"));
    let mut opts = AudioOptions {
        master: 100,
        ..AudioOptions::default()
    };
    opts.music.enabled = false;

    let def_id = cue_sound_id(SoundCue::Celebration(CelebrationId::Fireworks1), |name| {
        lib.sound(name).is_some()
    });
    let fallback_id = cue_sound_id(SoundCue::Celebration(CelebrationId::Trumpets2), |name| {
        lib.sound(name).is_some()
    });
    assert_eq!(def_id, "fireworks_1");
    assert_eq!(fallback_id, "fireworks_1");

    let mut def_eng = configured_engine(&lib, "default", opts, 1);
    def_eng.apply(Command::Play(lib.sound(def_id).unwrap()));
    let default_out = render_engine(&mut def_eng, 4 * SECOND);

    let mut ret_eng = configured_engine(&lib, "retro", opts, 1);
    ret_eng.apply(Command::Play(lib.sound(fallback_id).unwrap()));
    let retro_out = render_engine(&mut ret_eng, 4 * SECOND);

    assert!(peak(&default_out) > 0.01 && peak(&retro_out) > 0.01 && default_out != retro_out);

    let half = SECOND / 2;
    let start_rms = rms(&default_out[..half]);
    let mid_rms = rms(&default_out[SECOND..2 * SECOND]);
    let end_rms = rms(&default_out[3 * SECOND..3 * SECOND + half]);
    assert!(start_rms < mid_rms && end_rms < mid_rms);

    let mut disabled = opts;
    disabled.win.enabled = false;
    let mut silent_eng = configured_engine(&lib, "default", disabled, 1);
    silent_eng.apply(Command::Play(lib.sound("fireworks_1").unwrap()));
    assert!(
        render_engine(&mut silent_eng, SECOND)
            .iter()
            .all(|s| *s == 0.0)
    );
}

#[test]
fn settings_translation_maps_channels_genres_and_place() {
    let mut genres = MusicGenres::NONE;
    genres.set(MusicGenre::Jazz, true);
    let runner = to_runner_settings(&AudioSettings {
        style: "retro".to_owned(),
        audio: AudioOptions {
            enabled: false,
            master: 80,
            genres,
            ..AudioOptions::default()
        },
    });
    assert_eq!(runner.master, 0);
    assert_eq!(runner.style, "retro");
    assert!(runner.fades_on_win);
    assert!(runner.rules["jazz"].on);
    assert!(!runner.rules["calm"].on);

    assert_eq!(desired_scene(false, MusicPlace::InGameOnly), None);
    assert_eq!(desired_scene(true, MusicPlace::InGameOnly), Some("in-game"));
    assert_eq!(
        desired_scene(false, MusicPlace::Everywhere),
        Some("in-game")
    );
    assert_eq!(channel_tag(AudioChannel::Music), "music");
    assert_eq!(channel_tag(AudioChannel::Game), "board");
    assert_eq!(channel_tag(AudioChannel::Win), "win");
    assert_eq!(channel_tag(AudioChannel::Menu), "interface");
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
    audio.play(SoundCue::Celebration(CelebrationId::Fireworks1));
    assert_eq!(audio.status(), AudioStatus::NotBuilt);
    assert!(!audio.available());
}

#[cfg(not(feature = "audio"))]
#[test]
fn remote_is_reported_before_not_built() {
    assert_eq!(create(&REMOTE).status(), AudioStatus::RemoteSession);
}
