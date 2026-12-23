use std::sync::{Arc, Barrier, Mutex};
use std::time::{Duration, Instant};

use cpal::ErrorKind;
use tracing::Level;

use super::Player;
use super::STABLE_OUTPUT_DURATION;
use super::active::IDLE_PAUSE_DELAY;
use super::device::StreamOpError;
use super::fake_device_tests::{
    FakeHandle, FakeScript, FakeStream, ScriptOpener, broken_loader, bundle_loader,
};
use super::log_capture_tests;
use super::queue::QUEUE_CAPACITY;
use super::reopen::REOPEN_INTERVAL;
use super::shared::NoticeKind;
use super::tests::wait_until;
use super::tests::{finish_reopen, running_player};
use crate::settings::Settings;
use crate::test_support::{RATE, settings_with};

#[test]
fn player_tick_delivers_queued_backlog_without_another_command() {
    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = running_player(&script, load_calls, 7);
    player.configure(&settings_with("default", 100, true, &[]));
    let handle = script.handle(0);

    for _ in 1..QUEUE_CAPACITY {
        player.configure(&settings_with("default", 100, true, &[]));
    }
    player.scene(Some("in-game"));

    let _ = handle.pull(256);
    assert!(handle.pull(512).iter().all(|s| *s == 0.0));

    player.tick(Instant::now());
    assert!(handle.pull(512).iter().any(|s| s.abs() > 1e-4));
}

fn pause_by_idling(player: &mut Player<FakeStream>, handle: &FakeHandle, now: Instant) {
    let _ = handle.pull(RATE as usize * 2);
    player.tick(now);
    player.tick(now + IDLE_PAUSE_DELAY);
    assert!(player.is_paused());
}

fn quiet_board(master: u8, board_on: bool, board_level: u8) -> Settings {
    settings_with(
        "default",
        master,
        true,
        &[("music", false, 100), ("board", board_on, board_level)],
    )
}

#[test]
fn a_cue_under_an_inaudible_mix_neither_resumes_nor_is_heard_later() {
    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = running_player(&script, load_calls, 5);
    let handle = script.handle(0);
    player.configure(&quiet_board(0, true, 100));
    pause_by_idling(&mut player, &handle, Instant::now());

    player.play("card_pick");
    player.play("drum_roll_1");
    player.configure(&quiet_board(0, true, 80));
    assert!(player.is_paused());

    player.configure(&quiet_board(100, true, 100));
    assert!(!player.is_paused());
    assert!(handle.pull(1024).iter().all(|s| *s == 0.0));
}

#[test]
fn a_cue_of_a_muted_channel_does_not_resume() {
    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = running_player(&script, load_calls, 5);
    let handle = script.handle(0);
    let start = Instant::now();

    for (round, settings) in [quiet_board(100, false, 100), quiet_board(100, true, 0)]
        .iter()
        .enumerate()
    {
        let now = start + IDLE_PAUSE_DELAY * 2 * u32::try_from(round).unwrap();
        player.configure(settings);
        pause_by_idling(&mut player, &handle, now);
        player.play("card_pick");
        assert!(player.is_paused());
    }

    player.configure(&quiet_board(100, true, 100));
    assert!(!player.is_paused());
    assert!(handle.pull(1024).iter().all(|s| *s == 0.0));
}

#[test]
fn transient_resume_error_is_retried_on_tick() {
    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = running_player(&script, load_calls, 5);
    player.configure(&settings_with(
        "default",
        100,
        true,
        &[("music", false, 100)],
    ));

    let handle = script.handle(0);
    let _ = handle.pull(256);
    let t0 = Instant::now();
    player.tick(t0);
    player.tick(t0 + IDLE_PAUSE_DELAY);
    assert!(player.is_paused());

    script.push_play_error(StreamOpError::Cpal(cpal::Error::new(ErrorKind::Xrun)));
    player.play("card_pick");
    assert!(player.is_running());
    assert!(player.is_paused());

    player.tick(t0 + IDLE_PAUSE_DELAY + Duration::from_millis(50));
    assert!(player.is_running());
    assert!(!player.is_paused());
    assert!(handle.pull(512).iter().any(|s| s.abs() > 1e-4));
}

#[test]
fn dropping_player_while_reopen_blocks_does_not_wait_and_drops_late_stream() {
    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = running_player(&script, load_calls, 5);
    script
        .handle(0)
        .emit_error(NoticeKind::DeviceNotAvailable, Some("lost"));

    let barrier = Arc::new(Barrier::new(2));
    script.set_gate(Arc::clone(&barrier));
    script.push_ok(RATE);
    let t0 = Instant::now();
    player.tick(t0);
    assert!(player.is_reopening());

    assert!(wait_until(|| script.attempts() >= 2));
    assert_eq!(script.attempts(), 2);

    drop(player);
    assert_eq!(script.dropped_count(), 1);
    barrier.wait();

    assert!(wait_until(|| script.dropped_count() >= 2));
    assert_eq!(script.dropped_count(), 2);
}

#[test]
fn initial_open_failure_logs_only_its_kind_and_puts_backend_detail_at_debug() {
    log_capture_tests::start();
    let script = FakeScript::default();
    script.push_err();
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let player = Player::start_with(ScriptOpener(script), bundle_loader(load_calls), 3);
    assert!(!player.is_running());

    let warnings = log_capture_tests::messages(Level::WARN);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("no sound output"), "{warnings:?}");
    assert!(warnings[0].contains("DeviceNotAvailable"), "{warnings:?}");
    assert!(
        !warnings[0].contains("there is no default sound output device"),
        "{warnings:?}"
    );
    let debug = log_capture_tests::messages(Level::DEBUG);
    assert!(
        debug
            .iter()
            .any(|message| message.contains("there is no default sound output device")),
        "{debug:?}"
    );
}

#[test]
fn fatal_loss_and_immediate_reopen_failures_log_once_until_stable_or_changed() {
    log_capture_tests::start();

    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = running_player(&script, load_calls, 1);

    script
        .handle(0)
        .emit_error(NoticeKind::DeviceNotAvailable, Some("usb unplugged"));
    let t0 = Instant::now();
    script.push_ok(RATE);
    player.tick(t0);
    finish_reopen(&mut player, t0);
    let warnings = log_capture_tests::messages(Level::WARN);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("DeviceNotAvailable"), "{warnings:?}");
    assert!(!warnings[0].contains("usb unplugged"), "{warnings:?}");
    assert!(log_capture_tests::messages(Level::ERROR).is_empty());
    assert!(
        log_capture_tests::messages(Level::DEBUG)
            .iter()
            .any(|message| message.contains("usb unplugged")),
        "backend detail is missing from debug"
    );
    assert_eq!(log_capture_tests::messages(Level::INFO).len(), 1);

    let t1 = t0 + REOPEN_INTERVAL;
    script
        .handle(1)
        .emit_error(NoticeKind::DeviceNotAvailable, Some("usb unplugged"));
    script.push_ok(RATE);
    player.tick(t1);
    finish_reopen(&mut player, t1);
    assert_eq!(log_capture_tests::messages(Level::WARN).len(), 1);
    assert_eq!(log_capture_tests::messages(Level::INFO).len(), 1);

    let t2 = t1 + REOPEN_INTERVAL;
    script
        .handle(2)
        .emit_error(NoticeKind::PermissionDenied, Some("access denied"));
    script.push_ok(RATE);
    player.tick(t2);
    finish_reopen(&mut player, t2);
    let warnings = log_capture_tests::messages(Level::WARN);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings[1].contains("PermissionDenied"), "{warnings:?}");
    assert!(!warnings[1].contains("access denied"), "{warnings:?}");
    assert!(
        log_capture_tests::messages(Level::DEBUG)
            .iter()
            .any(|message| message.contains("access denied")),
        "backend detail is missing from debug"
    );
    assert_eq!(log_capture_tests::messages(Level::INFO).len(), 2);

    let t_stable = t2 + STABLE_OUTPUT_DURATION;
    player.tick(t_stable);
    script
        .handle(3)
        .emit_error(NoticeKind::PermissionDenied, Some("access denied"));
    script.push_ok(RATE);
    player.tick(t_stable);
    finish_reopen(&mut player, t_stable);
    assert_eq!(log_capture_tests::messages(Level::WARN).len(), 3);
    assert!(log_capture_tests::messages(Level::ERROR).is_empty());
    assert_eq!(log_capture_tests::messages(Level::INFO).len(), 3);
}

#[test]
fn library_load_failure_logs_reason_and_stops_reopen_attempts() {
    log_capture_tests::start();

    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = Player::start_with(
        ScriptOpener(script.clone()),
        broken_loader(Arc::clone(&load_calls)),
        9,
    );
    assert!(!player.is_running());
    assert!(player.is_library_failed());
    assert_eq!(script.attempts(), 1);
    assert_eq!(load_calls.lock().unwrap().len(), 1);
    assert_eq!(log_capture_tests::messages(Level::ERROR).len(), 1);
    assert!(log_capture_tests::messages(Level::ERROR)[0].contains("no sound styles provided"));

    let t0 = Instant::now();
    player.tick(t0);
    player.tick(t0 + Duration::from_secs(10));
    assert_eq!(script.attempts(), 1);
    assert_eq!(load_calls.lock().unwrap().len(), 1);
}

#[test]
fn a_held_music_stream_pauses_idle_and_the_release_wakes_it() {
    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = running_player(&script, load_calls, 5);
    player.configure(&settings_with("default", 100, true, &[]));
    player.scene(Some("in-game"));
    let handle = script.handle(0);
    assert!(handle.pull(512).iter().any(|s| s.abs() > 1e-4));

    player.hold_music(true);
    let fading = handle.pull(RATE as usize);
    assert!(fading[4096..].iter().all(|s| *s == 0.0));

    let t0 = Instant::now();
    player.tick(t0);
    assert!(!player.is_paused());
    player.tick(t0 + IDLE_PAUSE_DELAY);
    assert!(player.is_paused(), "held silence must let the stream pause");

    player.hold_music(true);
    assert!(player.is_paused(), "holding again must not wake the stream");
    let plays = handle.play_count();
    player.hold_music(false);
    assert!(!player.is_paused(), "the release must wake the stream");
    assert_eq!(handle.play_count(), plays + 1);
    let resumed = handle.pull(RATE as usize / 4);
    assert!(resumed.iter().any(|s| s.abs() > 1e-4));
}

#[test]
fn a_hold_survives_a_reopened_device_from_the_first_sample() {
    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = running_player(&script, load_calls, 5);
    player.configure(&settings_with("default", 100, true, &[]));
    player.scene(Some("in-game"));
    let first = script.handle(0);
    assert!(first.pull(512).iter().any(|s| s.abs() > 1e-4));

    player.hold_music(true);
    let held = first.pull(RATE as usize);
    assert!(held[4096..].iter().all(|s| *s == 0.0));

    first.emit_error(NoticeKind::DeviceNotAvailable, Some("device lost"));
    script.push_ok(RATE);
    let t0 = Instant::now();
    player.tick(t0);
    assert!(!player.is_running());
    finish_reopen(&mut player, t0);
    assert!(player.is_running());

    let second = script.handle(1);
    let reopened = second.pull(RATE as usize);
    assert!(
        reopened.iter().all(|s| *s == 0.0),
        "held music sounded on the reopened stream"
    );

    player.hold_music(false);
    let resumed = second.pull(RATE as usize);
    assert!(resumed[8192..].iter().any(|s| s.abs() > 1e-4));
}

#[test]
fn a_hold_before_the_first_stream_applies_when_the_library_loads() {
    let script = FakeScript::default();
    script.push_err();
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = Player::start_with(
        ScriptOpener(script.clone()),
        bundle_loader(Arc::clone(&load_calls)),
        3,
    );
    assert!(!player.is_running());
    player.configure(&settings_with("default", 100, true, &[]));
    player.scene(Some("in-game"));
    player.hold_music(true);

    script.push_ok(RATE);
    let t0 = Instant::now();
    player.tick(t0);
    finish_reopen(&mut player, t0);
    assert!(player.is_running());

    let handle = script.handle(0);
    let held = handle.pull(RATE as usize);
    assert!(
        held.iter().all(|s| *s == 0.0),
        "held music sounded when the library loaded late"
    );

    player.hold_music(false);
    let resumed = handle.pull(RATE as usize);
    assert!(resumed[8192..].iter().any(|s| s.abs() > 1e-4));
}
