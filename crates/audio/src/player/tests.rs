use std::sync::atomic::Ordering;
use std::sync::{Arc, Barrier, Mutex};
use std::time::{Duration, Instant};

use super::Player;
use super::active::IDLE_PAUSE_DELAY;
use super::fake_device_tests::{FakeScript, FakeStream, ScriptOpener, bundle_loader};
use super::shared::NoticeKind;
use crate::test_support::{RATE, settings_with};

/// How long a test waits for the background reopen thread. Generous because a loaded machine
/// (a full `cargo xtask check` beside other builds) can starve the thread for seconds; a passing
/// wait returns as soon as the condition holds, so the size costs nothing.
pub(super) const BACKGROUND_WAIT: Duration = Duration::from_secs(30);

/// Polls `done` until it holds or [`BACKGROUND_WAIT`] passes, sleeping briefly between polls so
/// the waiting test does not compete with the thread it waits for.
pub(super) fn wait_until(mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + BACKGROUND_WAIT;
    while !done() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    true
}

pub(super) fn finish_reopen(player: &mut Player<FakeStream>, now: Instant) {
    let finished = wait_until(|| {
        player.tick(now);
        !player.is_reopening()
    });
    assert!(finished, "reopen timed out");
}

pub(super) fn running_player(
    script: &FakeScript,
    load_calls: Arc<Mutex<Vec<u32>>>,
    music_seed: u64,
) -> Player<FakeStream> {
    let opener = ScriptOpener(script.clone());
    let player = Player::start_with(opener, bundle_loader(load_calls), music_seed);
    assert!(player.is_running(), "initial open succeeds");
    player
}

#[test]
fn reopen_is_nonblocking_throttles_and_reloads_on_sample_rate_change() {
    let script = FakeScript::default();
    script.push_ok(RATE);
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = running_player(&script, Arc::clone(&load_calls), 11);
    assert_eq!(load_calls.lock().unwrap().as_slice(), &[RATE]);

    player.configure(&settings_with("default", 100, true, &[]));
    player.scene(Some("in-game"));
    let first = script.handle(0);
    let block = first.pull(512);
    assert!(block.iter().any(|s| s.abs() > 1e-4));

    first.emit_error(NoticeKind::DeviceChanged, None);
    let t0 = Instant::now();
    player.tick(t0);
    assert!(player.is_running());
    assert_eq!(script.attempts(), 1);

    first.emit_error(NoticeKind::DeviceNotAvailable, Some("device lost"));
    script.push_err();
    player.tick(t0);
    assert!(!player.is_running());
    assert!(first.is_dropped());
    finish_reopen(&mut player, t0);
    assert!(!player.is_running());
    assert_eq!(script.attempts(), 2);

    player.tick(t0 + Duration::from_millis(1_999));
    assert_eq!(script.attempts(), 2);

    script.push_err();
    player.tick(t0 + Duration::from_millis(2_000));
    finish_reopen(&mut player, t0 + Duration::from_millis(2_000));
    assert_eq!(script.attempts(), 3);
    assert!(!player.is_running());

    let barrier = Arc::new(Barrier::new(2));
    script.set_gate(Arc::clone(&barrier));
    script.push_ok(88_200);
    let t2 = t0 + Duration::from_millis(4_000);
    player.tick(t2);
    assert!(player.is_reopening());
    barrier.wait();
    finish_reopen(&mut player, t2);

    assert!(player.is_running());
    assert_eq!(load_calls.lock().unwrap().as_slice(), &[RATE, 88_200]);
    let second = script.handle(1);
    let resumed = second.pull(1024);
    assert!(resumed.iter().any(|s| s.abs() > 1e-4));
}

#[test]
fn idle_stream_pauses_after_delay_and_resumes_without_losing_first_sound() {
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
    player.tick(t0 + IDLE_PAUSE_DELAY - Duration::from_millis(1));
    assert!(!player.is_paused());
    player.tick(t0 + IDLE_PAUSE_DELAY);
    assert!(player.is_paused());
    assert!(handle.is_paused());
    assert_eq!(handle.pause_count(), 1);

    let before_plays = handle.play_count();
    player.play("card_pick");
    assert!(!player.is_paused());
    assert!(!handle.is_paused());
    assert_eq!(handle.play_count(), before_plays + 1);

    let first_sound = handle.pull(512);
    assert!(
        first_sound.iter().any(|s| s.abs() > 1e-4),
        "first sound after idle pause was lost"
    );

    let settle = Duration::from_secs(2);
    let t1 = t0 + IDLE_PAUSE_DELAY + settle;
    player.tick(t1);
    player.tick(t1 + IDLE_PAUSE_DELAY + settle);
    assert!(!player.is_paused());

    let _ = handle.pull(RATE as usize * 2);
    let t2 = t1 + IDLE_PAUSE_DELAY + settle + Duration::from_secs(1);
    player.tick(t2);
    assert!(!player.is_paused());
    player.tick(t2 + IDLE_PAUSE_DELAY);
    assert!(player.is_paused());

    player.play("drum_roll_1");
    assert!(!player.is_paused());
    let win_block = handle.pull(512);
    assert!(win_block.iter().any(|s| s.abs() > 1e-4));
    let t3 = t2 + IDLE_PAUSE_DELAY + Duration::from_secs(1);
    player.tick(t3);
    player.tick(t3 + IDLE_PAUSE_DELAY);
    assert!(!player.is_paused(), "win sound must prevent idle pause");

    let _ = handle.pull(RATE as usize * 2);
    let t4 = t3 + IDLE_PAUSE_DELAY + Duration::from_secs(1);
    player.tick(t4);
    player.tick(t4 + IDLE_PAUSE_DELAY);
    assert!(player.is_paused());
}

#[test]
fn start_with_recovers_from_initial_failure_and_handles_unsupported_pause() {
    let script = FakeScript::default();
    script.unsupported_pause.store(true, Ordering::Relaxed);
    script.push_err();
    let load_calls = Arc::new(Mutex::new(Vec::new()));
    let mut player = Player::start_with(ScriptOpener(script.clone()), bundle_loader(load_calls), 3);
    assert!(!player.is_running());

    script.push_ok(RATE);
    let t0 = Instant::now();
    player.tick(t0);
    finish_reopen(&mut player, t0);
    assert!(player.is_running());

    let handle = script.handle(0);
    let _ = handle.pull(64);
    player.tick(t0 + Duration::from_secs(1));
    player.tick(t0 + Duration::from_secs(1) + IDLE_PAUSE_DELAY);
    assert!(!player.is_paused());
    assert_eq!(handle.pause_count(), 0);
}
