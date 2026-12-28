use oxysol_tui::audio::{AudioChannel, ChannelSettings};

use super::step::load_library;
use super::*;

const MAX_SECONDS: f32 = 0.3;
const LOUDEST_WINDOW: usize = SECOND / 20;
const STEP_HERTZ: usize = 880;
/// Whole waves of the step between two repeats, where the notes add up most: 20 to 40 repeats a second.
const WAVES_PER_REPEAT: std::ops::RangeInclusive<usize> = 22..=44;
const NEW_CUES: [SoundCue; 5] = [
    SoundCue::MenuOpen,
    SoundCue::MenuBack,
    SoundCue::MenuToggle,
    SoundCue::MenuStep(AudioChannel::Effects),
    SoundCue::MenuUnavailable,
];

fn library() -> Arc<Library> {
    Arc::new(load_library(RATE).expect("embedded assets load"))
}

fn full_level() -> AudioOptions {
    let mut options = AudioOptions {
        master: 100,
        ..AudioOptions::default()
    };
    options.game_music.enabled = false;
    options.menu_music.enabled = false;
    options
}

fn only(channel: AudioChannel) -> AudioOptions {
    let off = ChannelSettings {
        enabled: false,
        level: 100,
    };
    let mut options = AudioOptions {
        game_music: off,
        menu_music: off,
        win_music: off,
        effects: off,
        ..full_level()
    };
    match channel {
        AudioChannel::GameMusic => options.game_music.enabled = true,
        AudioChannel::MenuMusic => options.menu_music.enabled = true,
        AudioChannel::WinMusic => options.win_music.enabled = true,
        AudioChannel::Effects => options.effects.enabled = true,
    }
    options
}

fn play(engine: &mut Engine, lib: &Library, cue: SoundCue) {
    let key = lib.sound(cue_sound_id(cue)).expect("the cue has a sound");
    engine.apply(Command::Play(key));
}

fn rendered(lib: &Arc<Library>, style: &str, options: AudioOptions, cue: SoundCue) -> Vec<f32> {
    let mut engine = configured_engine(lib, style, options, 1);
    play(&mut engine, lib, cue);
    render_engine(&mut engine, SECOND)
}

fn seconds(samples: &[f32]) -> f32 {
    let end = samples.iter().rposition(|sample| *sample != 0.0);
    end.map_or(0, |last| last + 1) as f32 / RATE as f32
}

fn loudest_window(samples: &[f32]) -> f32 {
    samples
        .windows(LOUDEST_WINDOW)
        .step_by(LOUDEST_WINDOW / 10)
        .map(rms)
        .fold(0.0, f32::max)
}

#[test]
fn the_new_menu_cues_are_short_and_never_louder_than_the_select() {
    let lib = library();
    for style in style_list() {
        let select = rendered(&lib, &style.id, full_level(), SoundCue::MenuSelect);
        for cue in NEW_CUES {
            let sound = rendered(&lib, &style.id, full_level(), cue);
            let length = seconds(&sound);
            assert!(
                length > 0.0 && length < MAX_SECONDS,
                "{cue:?} in {} lasts {length} s",
                style.id
            );
            assert!(peak(&sound) <= peak(&select), "{cue:?} in {}", style.id);
            assert!(
                loudest_window(&sound) <= loudest_window(&select),
                "{cue:?} in {}",
                style.id
            );
        }
    }
}

#[test]
fn a_menu_cue_sounds_on_its_own_channel_only() {
    let lib = library();
    let steps = AudioChannel::ALL.map(SoundCue::MenuStep);
    for style in style_list() {
        for cue in NEW_CUES.into_iter().chain(steps) {
            for channel in AudioChannel::ALL {
                let sound = rendered(&lib, &style.id, only(channel), cue);
                assert_eq!(
                    peak(&sound) > 0.0,
                    channel == cue.channel(),
                    "{cue:?} in {} with only {channel:?} on",
                    style.id
                );
            }
        }
    }
}

#[test]
fn a_step_sounds_at_the_new_level_of_the_effects_channel() {
    let lib = library();
    let step = SoundCue::MenuStep(AudioChannel::Effects);
    let full = rendered(&lib, "default", full_level(), step);
    let mut half = full_level();
    half.effects.level = 50;
    let mut engine = configured_engine(&lib, "default", full_level(), 1);
    engine.apply(Command::Configure(lib.mix(&to_runner_settings(
        &AudioSettings {
            style: "default".to_owned(),
            audio: half,
        },
    ))));
    play(&mut engine, &lib, step);
    let ratio = peak(&render_engine(&mut engine, SECOND)) / peak(&full);
    assert!((ratio - 0.5).abs() < 0.01, "{ratio}");
}

#[test]
fn a_step_held_down_stays_below_one_select() {
    let lib = library();
    for style in style_list() {
        let select = rendered(&lib, &style.id, full_level(), SoundCue::MenuSelect);
        for waves in WAVES_PER_REPEAT {
            let gap = waves * SECOND / STEP_HERTZ;
            let mut engine = configured_engine(&lib, &style.id, full_level(), 1);
            let mut held = Vec::new();
            for _ in 0..SECOND / gap {
                play(&mut engine, &lib, SoundCue::MenuStep(AudioChannel::Effects));
                held.extend(render_engine(&mut engine, gap));
            }
            assert!(peak(&held) <= peak(&select), "{waves} in {}", style.id);
            assert!(
                loudest_window(&held) <= loudest_window(&select),
                "{waves} in {}",
                style.id
            );
        }
    }
}

#[test]
fn a_step_on_the_win_channel_does_not_cut_the_win_piece() {
    let lib = library();
    let mut engine = configured_engine(&lib, "default", full_level(), 1);
    play(
        &mut engine,
        &lib,
        SoundCue::Celebration(CelebrationId::DrumRoll1),
    );
    let mut undisturbed = configured_engine(&lib, "default", full_level(), 1);
    play(
        &mut undisturbed,
        &lib,
        SoundCue::Celebration(CelebrationId::DrumRoll1),
    );
    render_engine(&mut engine, SECOND);
    render_engine(&mut undisturbed, SECOND);
    play(
        &mut engine,
        &lib,
        SoundCue::MenuStep(AudioChannel::WinMusic),
    );
    assert_ne!(
        render_engine(&mut engine, SECOND),
        render_engine(&mut undisturbed, SECOND)
    );
    assert!(engine.is_win_playing());
    assert_eq!(
        render_engine(&mut engine, SECOND),
        render_engine(&mut undisturbed, SECOND)
    );
}
