use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex, PoisonError};
use std::time::{Duration, Instant};

use cpal::ErrorKind;
use tracing::Level;

use super::Player;
use super::STABLE_OUTPUT_DURATION;
use super::active::IDLE_PAUSE_DELAY;
use super::device::StreamOpError;
use super::fake_device::{FakeHandle, FakeScript, FakeStream, ScriptOpener, broken_loader};
use super::queue::QUEUE_CAPACITY;
use super::reopen::REOPEN_INTERVAL;
use super::shared::NoticeKind;
use super::tests::{finish_reopen, running_player};
use crate::settings::Settings;
use crate::test_support::{RATE, settings_with};

#[derive(Default)]
struct LogRecord {
    errors: Mutex<Vec<String>>,
    infos: AtomicUsize,
}

struct TestSubscriber(Arc<LogRecord>);

impl tracing::Subscriber for TestSubscriber {
    fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
        *metadata.level() <= Level::INFO
    }

    fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        if *event.metadata().level() == Level::ERROR {
            let mut text = String::new();
            let mut visitor = MessageVisitor(&mut text);
            event.record(&mut visitor);
            self.0
                .errors
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(text);
        } else if *event.metadata().level() == Level::INFO {
            self.0.infos.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn enter(&self, _span: &tracing::span::Id) {}

    fn exit(&self, _span: &tracing::span::Id) {}
}

struct MessageVisitor<'a>(&'a mut String);

impl tracing::field::Visit for MessageVisitor<'_> {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        if !self.0.is_empty() {
            self.0.push(' ');
        }
        self.0.push_str(&format!("{}={value:?}", field.name()));
    }
}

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

    let deadline = Instant::now() + Duration::from_secs(2);
    while script.attempts() < 2 && Instant::now() < deadline {
        std::thread::yield_now();
    }
    assert_eq!(script.attempts(), 2);

    drop(player);
    assert_eq!(script.dropped_count(), 1);
    barrier.wait();

    let drop_deadline = Instant::now() + Duration::from_secs(2);
    while script.dropped_count() < 2 && Instant::now() < drop_deadline {
        std::thread::yield_now();
    }
    assert_eq!(script.dropped_count(), 2);
}

#[test]
fn fatal_loss_and_immediate_reopen_failures_log_once_until_stable_or_changed() {
    let logs = Arc::new(LogRecord::default());
    let _guard = tracing::subscriber::set_default(TestSubscriber(Arc::clone(&logs)));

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
    assert_eq!(logs.errors.lock().unwrap().len(), 1);
    assert!(logs.errors.lock().unwrap()[0].contains("usb unplugged"));
    assert_eq!(logs.infos.load(Ordering::Relaxed), 1);

    let t1 = t0 + REOPEN_INTERVAL;
    script
        .handle(1)
        .emit_error(NoticeKind::DeviceNotAvailable, Some("usb unplugged"));
    script.push_ok(RATE);
    player.tick(t1);
    finish_reopen(&mut player, t1);
    assert_eq!(logs.errors.lock().unwrap().len(), 1);
    assert_eq!(logs.infos.load(Ordering::Relaxed), 1);

    let t2 = t1 + REOPEN_INTERVAL;
    script
        .handle(2)
        .emit_error(NoticeKind::PermissionDenied, Some("access denied"));
    script.push_ok(RATE);
    player.tick(t2);
    finish_reopen(&mut player, t2);
    assert_eq!(logs.errors.lock().unwrap().len(), 2);
    assert!(logs.errors.lock().unwrap()[1].contains("access denied"));
    assert_eq!(logs.infos.load(Ordering::Relaxed), 2);

    let t_stable = t2 + STABLE_OUTPUT_DURATION;
    player.tick(t_stable);
    script
        .handle(3)
        .emit_error(NoticeKind::PermissionDenied, Some("access denied"));
    script.push_ok(RATE);
    player.tick(t_stable);
    finish_reopen(&mut player, t_stable);
    assert_eq!(logs.errors.lock().unwrap().len(), 3);
    assert_eq!(logs.infos.load(Ordering::Relaxed), 3);
}

#[test]
fn library_load_failure_logs_reason_and_stops_reopen_attempts() {
    let logs = Arc::new(LogRecord::default());
    let _guard = tracing::subscriber::set_default(TestSubscriber(Arc::clone(&logs)));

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
    assert_eq!(logs.errors.lock().unwrap().len(), 1);
    assert!(logs.errors.lock().unwrap()[0].contains("no sound styles provided"));

    let t0 = Instant::now();
    player.tick(t0);
    player.tick(t0 + Duration::from_secs(10));
    assert_eq!(script.attempts(), 1);
    assert_eq!(load_calls.lock().unwrap().len(), 1);
}
