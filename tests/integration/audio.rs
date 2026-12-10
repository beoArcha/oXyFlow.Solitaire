//! Sound at the application boundary. A session without sound, or with a device that fails to open, is
//! still a working game; the sound options report themselves as unavailable.

use std::time::{Duration, Instant};

use oxysol::audio;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::storage::memory::MemoryStorage;
use oxysol_tui::{Audio, AudioStatus, Settings};

use super::support::app::TestApp;

const LOCAL: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};
const REMOTE: TerminalCaps = TerminalCaps {
    remote: true,
    ..LOCAL
};
const SEED: u64 = 7;

#[test]
fn old_json_settings_keep_the_same_audible_result() {
    let old: Settings =
        serde_json::from_str(r#"{"volume":35,"cues":false,"music":true,"sound_style":"retro"}"#)
            .expect("the old JSON settings parse");
    let audio = old.audio();
    assert_eq!(audio.style, "retro");
    assert_eq!(audio.audio.master, 35);
    assert!(audio.audio.music.enabled);
    assert!(!audio.audio.game.enabled);
    assert!(!audio.audio.win.enabled);
    assert!(!audio.audio.menu.enabled);
    for channel in oxysol_tui::audio::AudioChannel::ALL {
        assert_eq!(audio.audio.channel(channel).level, 100);
    }
}

fn app_with_audio(audio: Box<dyn Audio>) -> TestApp {
    TestApp::with_audio(Box::new(MemoryStorage::new()), audio, SEED)
}

fn play_menu_and_quit(app: &mut TestApp) {
    app.press(KeyCode::Down);
    app.press(KeyCode::Up);
    app.type_char('q');
    app.press(KeyCode::Left);
    app.press(KeyCode::Enter);
    assert!(app.app.should_quit());
}

#[test]
fn a_remote_session_runs_without_sound() {
    let audio = audio::create(&REMOTE);
    assert_eq!(audio.status(), AudioStatus::RemoteSession);
    assert!(!audio.available());
    let mut app = app_with_audio(audio);
    play_menu_and_quit(&mut app);
}

#[test]
fn a_remote_session_never_reopens_on_tick() {
    let mut audio = audio::create(&REMOTE);
    let start = Instant::now();
    audio.tick(start);
    audio.tick(start + Duration::from_secs(5));
    assert_eq!(audio.status(), AudioStatus::RemoteSession);

    let mut app = app_with_audio(audio::create(&REMOTE));
    app.tick_at(start);
    app.tick_at(start + Duration::from_secs(5));
    assert!(!app.app.should_quit());
}

#[cfg(feature = "audio")]
mod device_tests;
