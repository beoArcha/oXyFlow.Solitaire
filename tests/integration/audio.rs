//! Sound at the application boundary. A session without sound, or with a device that fails to open, is
//! still a working game; the sound options report themselves as unavailable.

use std::time::{Duration, Instant};

use oxysol::audio;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::storage::memory::MemoryStorage;
use oxysol_tui::{Audio, AudioStatus};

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
const RECENT: Duration = Duration::from_secs(5);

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
fn a_remote_session_runs_without_sound_and_never_reopens_on_tick() {
    let start = Instant::now();
    let mut audio = audio::create(&REMOTE);
    audio.tick(start);
    audio.tick(start + RECENT);
    assert_eq!(audio.status(), AudioStatus::RemoteSession);
    assert!(!audio.available());

    let mut app = app_with_audio(audio);
    app.wait(RECENT.as_secs());
    assert!(!app.app.should_quit());
    play_menu_and_quit(&mut app);
}

#[cfg(feature = "audio")]
mod device_tests;
