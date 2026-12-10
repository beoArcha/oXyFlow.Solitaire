//! The sound device behind the application: an opener that scripts a rate or a failure per open,
//! a lost stream, and the reopen on the next ticks.

use std::sync::Arc;
use std::time::{Duration, Instant};

use oxysol::audio::{self, assets, to_runner_settings};
use oxysol_audio::{Command, Engine, Library};
use oxysol_tui::audio::{
    AudioChannel, AudioOptions, ChannelSettings, MusicGenre, MusicGenres, MusicPlace,
};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::{AudioSettings, AudioStatus, CelebrationId, SoundCue};

use self::fake::FakeScript;
use super::{LOCAL, app_with_audio, play_menu_and_quit};
use crate::support::menu::{open_main_menu, open_settings_tab};

mod fake;

const BLOCK_FRAMES: usize = 512;

/// The guard against a test that waits forever. The waits below end on the worker's answer, not on
/// this clock: a busy machine takes as long as it needs to get the worker scheduled.
const WAIT_LIMIT: Duration = Duration::from_secs(60);
const WAIT_PAUSE: Duration = Duration::from_millis(1);

fn settings() -> AudioSettings {
    AudioSettings {
        style: "default".to_owned(),
        audio: AudioOptions::default(),
    }
}

/// Ticks until `done` holds. The worker sends its result after the opener returns, so the interface
/// keeps ticking until it collects the answer: a started output, or a failed open.
fn tick_until(done: impl Fn() -> bool, tick: &mut dyn FnMut()) {
    let deadline = Instant::now() + WAIT_LIMIT;
    while !done() {
        assert!(
            Instant::now() < deadline,
            "the audio worker did not answer within {WAIT_LIMIT:?}"
        );
        tick();
        std::thread::sleep(WAIT_PAUSE);
    }
}

fn active_blocks(mut pull: impl FnMut(&mut [f32]), max: usize) -> usize {
    let mut block = [0.0_f32; BLOCK_FRAMES];
    let mut last = 0;
    for idx in 1..=max {
        pull(&mut block);
        if block.iter().any(|s| s.abs() > 1e-6) {
            last = idx;
        }
    }
    last
}

#[test]
fn a_failing_device_runs_without_sound() {
    let script = FakeScript::default();
    script.push_err();
    let audio = audio::with_opener(script.opener(), 0);
    assert_eq!(audio.status(), AudioStatus::NoDevice);
    assert!(!audio.available());
    let mut app = app_with_audio(audio);
    play_menu_and_quit(&mut app);
}

#[test]
fn a_failing_device_accepts_settings_and_cues() {
    let script = FakeScript::default();
    script.push_err();
    let mut audio = audio::with_opener(script.opener(), 0);
    audio.configure(&settings());
    audio.play(SoundCue::CardPick);
    audio.stop(AudioChannel::Win);
    assert!(!audio.available());
}

#[test]
#[ignore = "plays the default sound style on the default sound device; run by hand with --ignored"]
fn the_default_style_plays_on_the_default_device() {
    let mut audio = audio::create(&LOCAL);
    audio.configure(&settings());
    assert!(audio.available());
    audio.play(SoundCue::CardPick);
    std::thread::sleep(Duration::from_millis(800));
    audio.play(SoundCue::Celebration(CelebrationId::DrumRoll1));
    std::thread::sleep(Duration::from_millis(2_000));
    assert!(audio.available());
}

#[test]
fn fatal_loss_drops_stream_throttles_reopen_to_two_seconds_and_recovers() {
    let script = FakeScript::default();
    script.push_ok(44_100);
    let mut audio = audio::with_opener(script.opener(), 11);
    let mut opts = settings();
    opts.audio.music.enabled = true;
    opts.audio.music_place = MusicPlace::Everywhere;
    audio.set_in_game(true);
    audio.configure(&opts);
    assert_eq!(audio.status(), AudioStatus::Ready);
    let first = script.handle(0);
    let first_samples = first.pull(22_050);
    assert!(first_samples.iter().any(|s| s.abs() > 1e-4));

    let t0 = Instant::now();
    first.fail();
    assert_eq!(audio.status(), AudioStatus::NoDevice);
    script.push_err();
    audio.tick(t0);
    tick_until(|| script.failed() == 1, &mut || audio.tick(t0));
    assert!(first.is_dropped());
    assert_eq!(script.attempts(), 2);

    audio.tick(t0 + Duration::from_millis(1_999));
    assert_eq!(script.attempts(), 2);

    script.push_ok(44_100);
    let t1 = t0 + Duration::from_millis(2_000);
    audio.tick(t1);
    tick_until(|| script.started() == 2, &mut || audio.tick(t1));
    assert_eq!(audio.status(), AudioStatus::Ready);
    let second_samples = script.handle(1).pull(22_050);
    assert!(second_samples.iter().any(|s| s.abs() > 1e-4));
    assert_ne!(second_samples, first_samples);
}

#[test]
fn reopening_at_a_new_sample_rate_reloads_assets_and_preserves_settings_and_state() {
    let script = FakeScript::default();
    script.push_ok(44_100);
    let mut audio = audio::with_opener(script.opener(), 77);
    let mut genres = MusicGenres::NONE;
    genres.set(MusicGenre::Electro, true);
    let mut opts = AudioOptions {
        master: 75,
        genres,
        music_place: MusicPlace::InGameOnly,
        ..AudioOptions::default()
    };
    opts.music = ChannelSettings {
        enabled: true,
        level: 80,
    };
    opts.game = ChannelSettings {
        enabled: false,
        level: 40,
    };
    opts.win = ChannelSettings {
        enabled: true,
        level: 90,
    };
    opts.menu = ChannelSettings {
        enabled: false,
        level: 20,
    };
    let chosen = AudioSettings {
        style: "retro".to_owned(),
        audio: opts,
    };

    audio.set_in_game(true);
    audio.configure(&chosen);
    assert!(script.handle(0).pull(4_096).iter().any(|s| s.abs() > 1e-6));

    script.handle(0).fail();
    script.push_ok(88_200);
    let now = Instant::now();
    audio.tick(now);
    tick_until(|| script.started() == 2, &mut || audio.tick(now));
    assert_eq!(audio.status(), AudioStatus::Ready);
    let second = script.handle(1);
    assert!(second.pull(BLOCK_FRAMES).iter().any(|s| s.abs() > 1e-6));

    audio.set_in_game(false);
    drop(second.pull(88_200));
    assert!(second.pull(BLOCK_FRAMES * 4).iter().all(|s| *s == 0.0));
    audio.play(SoundCue::CardPick);
    assert!(second.pull(BLOCK_FRAMES * 4).iter().all(|s| *s == 0.0));

    let lib_44k =
        Arc::new(Library::load(assets::embedded(), 44_100).expect("embedded 44.1k library loads"));
    let mut ref_win = Engine::new(Arc::clone(&lib_44k), 0);
    ref_win.apply(Command::Configure(
        lib_44k.mix(&to_runner_settings(&chosen)),
    ));
    ref_win.apply(Command::Play(
        lib_44k.sound("drum_roll_1").expect("drum_roll_1 resolves"),
    ));
    let blocks_44k = active_blocks(|out| ref_win.fill(out), 1_300);
    audio.play(SoundCue::Celebration(CelebrationId::DrumRoll1));
    let blocks_88k = active_blocks(|out| second.fill(out), 2_600);
    assert!(blocks_44k > 0 && (blocks_44k * 2 - 2..=blocks_44k * 2 + 2).contains(&blocks_88k));

    let mut cue_opts = opts;
    cue_opts.game.enabled = true;
    let updated = AudioSettings {
        style: "retro".to_owned(),
        audio: cue_opts,
    };
    let mut ref_cue = Engine::new(Arc::clone(&lib_44k), 0);
    ref_cue.apply(Command::Configure(
        lib_44k.mix(&to_runner_settings(&updated)),
    ));
    ref_cue.apply(Command::Play(
        lib_44k.sound("card_pick").expect("card_pick resolves"),
    ));
    let cue_44k = active_blocks(|out| ref_cue.fill(out), 200);
    audio.configure(&updated);
    audio.play(SoundCue::CardPick);
    let cue_88k = active_blocks(|out| second.fill(out), 400);
    assert!(cue_44k > 0 && (cue_44k * 2 - 2..=cue_44k * 2 + 2).contains(&cue_88k));

    audio.set_in_game(true);
    assert!(second.pull(BLOCK_FRAMES * 8).iter().any(|s| s.abs() > 1e-6));
}

#[test]
fn app_tick_reopens_device_and_settings_reflect_every_state() {
    let script = FakeScript::default();
    script.push_ok(44_100);
    let mut app = app_with_audio(audio::with_opener(script.opener(), 7));
    open_main_menu(&mut app, "common.menu.settings");
    open_settings_tab(&mut app, "settings.tab.sound");
    app.press(KeyCode::Down);
    assert_eq!(app.app.settings().sound_style, "default");
    app.press(KeyCode::Right);
    assert_eq!(app.app.settings().sound_style, "retro");

    let t0 = Instant::now();
    script.handle(0).fail();
    script.push_err();
    app.tick_at(t0);
    tick_until(|| script.failed() == 1, &mut || app.tick_at(t0));
    assert_eq!(script.attempts(), 2);
    app.press(KeyCode::Right);
    assert_eq!(app.app.settings().sound_style, "retro");

    app.tick_at(t0 + Duration::from_secs(1));
    assert_eq!(script.attempts(), 2);
    app.press(KeyCode::Right);
    assert_eq!(app.app.settings().sound_style, "retro");

    script.push_ok(48_000);
    let t2 = t0 + Duration::from_secs(2);
    app.tick_at(t2);
    tick_until(|| script.started() == 2, &mut || app.tick_at(t2));
    assert_eq!(script.attempts(), 3);
    app.press(KeyCode::Right);
    assert_eq!(app.app.settings().sound_style, "default");
}
