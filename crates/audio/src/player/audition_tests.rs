use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::active::IDLE_PAUSE_DELAY;
use super::fake_device::FakeScript;
use super::queue::QUEUE_CAPACITY;
use super::shared::NoticeKind;
use super::tests::{finish_reopen, running_player};
use crate::test_support::{RATE, settings_with};

const CLIP: [(&str, Duration); 1] = [("jazz_1", Duration::from_millis(200))];
const SECOND: usize = RATE as usize;

fn script() -> FakeScript {
    let script = FakeScript::default();
    script.push_ok(RATE);
    script
}

fn is_heard(samples: &[f32]) -> bool {
    samples.iter().any(|s| s.abs() > 1e-4)
}

#[test]
fn an_audition_runs_from_the_request_until_it_ends_by_itself_or_is_ended() {
    let script = script();
    let mut player = running_player(&script, Arc::new(Mutex::new(Vec::new())), 5);
    player.configure(&settings_with(
        "default",
        100,
        true,
        &[("music", false, 100)],
    ));
    assert!(!player.is_auditioning());

    player.audition(&CLIP);
    assert!(player.is_auditioning());
    assert!(is_heard(&script.handle(0).pull(2048)));
    assert!(player.is_auditioning());
    script.handle(0).pull(SECOND);
    assert!(!player.is_auditioning());

    player.audition(&CLIP);
    script.handle(0).pull(2048);
    player.end_audition();
    assert!(!player.is_auditioning());
    script.handle(0).pull(2048);
    assert!(!is_heard(&script.handle(0).pull(2048)));
    assert!(!player.is_auditioning());
}

#[test]
fn an_audition_wakes_a_paused_output_and_survives_a_full_queue() {
    let script = script();
    let mut player = running_player(&script, Arc::new(Mutex::new(Vec::new())), 5);
    let quiet = settings_with("default", 100, true, &[("music", false, 100)]);
    player.configure(&quiet);
    let handle = script.handle(0);
    handle.pull(256);
    let now = Instant::now();
    player.tick(now);
    player.tick(now + IDLE_PAUSE_DELAY);
    assert!(player.is_paused());
    for _ in 0..=QUEUE_CAPACITY {
        player.configure(&quiet);
    }

    player.audition(&CLIP);
    assert!(!player.is_paused());
    handle.pull(256);
    assert!(player.is_auditioning());
    player.tick(now + IDLE_PAUSE_DELAY);
    assert!(is_heard(&handle.pull(2048)));
}

#[test]
fn a_lost_output_ends_the_audition_and_the_reopened_one_does_not_take_it_up() {
    let script = script();
    let mut player = running_player(&script, Arc::new(Mutex::new(Vec::new())), 5);
    player.configure(&settings_with(
        "default",
        100,
        true,
        &[("music", false, 100)],
    ));
    player.audition(&CLIP);
    script.handle(0).pull(256);
    script
        .handle(0)
        .emit_error(NoticeKind::DeviceNotAvailable, None);
    script.push_ok(RATE);
    let now = Instant::now();
    player.tick(now);
    assert!(!player.is_auditioning());
    finish_reopen(&mut player, now);
    assert!(player.is_running());
    assert!(!player.is_auditioning());
    assert!(!is_heard(&script.handle(1).pull(2048)));

    player.audition(&CLIP);
    assert!(player.is_auditioning());
    assert!(is_heard(&script.handle(1).pull(2048)));
}
