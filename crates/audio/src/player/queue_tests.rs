use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use cpal::ErrorKind;
use tracing::Level;

use super::device::classify_cpal_error;
use super::queue::{CallbackProcessor, ChannelDisconnected, QUEUE_CAPACITY, command_channel};
use super::shared::CallbackShared;
use crate::engine::{Command, Engine, PlaylistState};
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const TRANSIENT_KINDS: [ErrorKind; 3] = [
    ErrorKind::DeviceChanged,
    ErrorKind::Xrun,
    ErrorKind::RealtimeDenied,
];

const FATAL_KINDS: [ErrorKind; 11] = [
    ErrorKind::DeviceBusy,
    ErrorKind::DeviceNotAvailable,
    ErrorKind::HostUnavailable,
    ErrorKind::InvalidInput,
    ErrorKind::PermissionDenied,
    ErrorKind::ResourceExhausted,
    ErrorKind::StreamInvalidated,
    ErrorKind::UnsupportedConfig,
    ErrorKind::UnsupportedOperation,
    ErrorKind::BackendError,
    ErrorKind::Other,
];

struct ErrorCounter {
    events: Arc<AtomicUsize>,
}

impl tracing::Subscriber for ErrorCounter {
    fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
        *metadata.level() <= Level::WARN
    }

    fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        if *event.metadata().level() <= Level::WARN {
            self.events.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn enter(&self, _span: &tracing::span::Id) {}

    fn exit(&self, _span: &tracing::span::Id) {}
}

#[test]
fn full_queue_keeps_newest_configure_scene_and_stop_and_flushes_in_order() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();
    let main_menu = lib.tag("main-menu").unwrap();
    let board = lib.tag("board").unwrap();
    let win_tag = lib.tag("win").unwrap();
    let pick = lib.sound("card_pick").unwrap();
    let drum = lib.sound("drum_roll_1").unwrap();

    let (mut sender, rx) = command_channel(QUEUE_CAPACITY);
    let shared = Arc::new(CallbackShared::new(PlaylistState::new(7)));
    let mut engine = Engine::new(Arc::clone(&lib), 7);
    let init_mix = lib.mix(&settings_with("default", 100, true, &[]));
    engine.apply(Command::Configure(init_mix));
    engine.apply(Command::Play(drum));
    engine.apply(Command::Play(pick));
    let mut processor = CallbackProcessor::new(engine, rx, Arc::clone(&shared));

    for _ in 0..QUEUE_CAPACITY {
        sender.send(Command::Play(pick)).unwrap();
    }

    let first_mix = lib.mix(&settings_with("default", 50, true, &[]));
    let final_mix = lib.mix(&settings_with("retro", 0, true, &[]));
    sender.send(Command::Configure(first_mix)).unwrap();
    sender.send(Command::Scene(Some(in_game))).unwrap();
    sender.send(Command::Stop(board)).unwrap();
    sender.send(Command::Stop(win_tag)).unwrap();
    sender.send(Command::Configure(final_mix)).unwrap();
    sender.send(Command::Scene(Some(main_menu))).unwrap();
    sender.send(Command::Play(pick)).unwrap();
    assert_eq!(sender.backlog_len(), 4);

    let mut buf = [0.0_f32; 512];
    processor.render(&mut buf);
    assert_eq!(sender.backlog_len(), 4);

    sender.flush().unwrap();
    assert_eq!(sender.backlog_len(), 0);
    processor.render(&mut buf);

    assert!(shared.is_silent());
    assert!(!processor.engine().is_win_playing());
    assert!(matches!(
        processor.engine().current_music(),
        Some("menu_001" | "menu_002")
    ));
}

#[test]
fn partial_drain_preserves_order_and_drops_play_while_backlog_exists() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let board = lib.tag("board").unwrap();
    let in_game = lib.tag("in-game").unwrap();
    let main_menu = lib.tag("main-menu").unwrap();
    let pick = lib.sound("card_pick").unwrap();

    let (mut sender, rx) = command_channel(2);
    let active_mix = lib.mix(&settings_with("default", 100, true, &[]));

    sender.send(Command::Configure(active_mix)).unwrap();
    sender.send(Command::Play(pick)).unwrap();
    sender.send(Command::Scene(Some(in_game))).unwrap();
    sender.send(Command::Stop(board)).unwrap();
    sender.send(Command::Scene(Some(main_menu))).unwrap();
    sender.send(Command::Play(pick)).unwrap();
    assert_eq!(sender.backlog_len(), 2);

    assert!(matches!(rx.try_recv(), Ok(Command::Configure(_))));
    assert_eq!(sender.backlog_len(), 2);

    sender.flush().unwrap();
    assert_eq!(sender.backlog_len(), 1);
    assert!(matches!(rx.try_recv(), Ok(Command::Play(_))));
    assert!(matches!(rx.try_recv(), Ok(Command::Stop(tag)) if tag == board));

    sender.flush().unwrap();
    assert_eq!(sender.backlog_len(), 0);
    assert!(matches!(rx.try_recv(), Ok(Command::Scene(Some(tag))) if tag == main_menu));
    assert!(rx.try_recv().is_err());

    sender.send(Command::Play(pick)).unwrap();
    sender.send(Command::Play(pick)).unwrap();
    sender.send(Command::Stop(board)).unwrap();
    assert_eq!(sender.backlog_len(), 1);
    sender.send(Command::Play(pick)).unwrap();
    assert_eq!(sender.backlog_len(), 1);

    let shared = Arc::new(CallbackShared::new(PlaylistState::new(1)));
    let mut engine = Engine::new(Arc::clone(&lib), 1);
    engine.apply(Command::Configure(active_mix));
    let mut processor = CallbackProcessor::new(engine, rx, Arc::clone(&shared));
    processor.process_commands();
    sender.flush().unwrap();
    let mut silence = [0.0_f32; RATE as usize / 2];
    processor.render(&mut silence);
    assert!(shared.is_silent());
}

#[test]
fn backlog_stays_bounded_under_repeated_commands() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let board = lib.tag("board").unwrap();
    let win_tag = lib.tag("win").unwrap();
    let in_game = lib.tag("in-game").unwrap();
    let pick = lib.sound("card_pick").unwrap();
    let mix = lib.mix(&settings_with("default", 100, true, &[]));

    let (mut sender, _rx) = command_channel(1);
    sender.send(Command::Play(pick)).unwrap();
    for _ in 0..500 {
        sender.send(Command::Configure(mix)).unwrap();
        sender.send(Command::Scene(Some(in_game))).unwrap();
        sender.send(Command::HoldMusic(true)).unwrap();
        sender.send(Command::Stop(board)).unwrap();
        sender.send(Command::Stop(win_tag)).unwrap();
        sender.send(Command::Play(pick)).unwrap();
    }
    assert_eq!(sender.backlog_len(), 5);
}

#[test]
fn full_queue_keeps_only_the_newest_hold() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let pick = lib.sound("card_pick").unwrap();

    let (mut sender, rx) = command_channel(1);
    sender.send(Command::Play(pick)).unwrap();
    sender.send(Command::HoldMusic(true)).unwrap();
    sender.send(Command::HoldMusic(false)).unwrap();
    sender.send(Command::HoldMusic(true)).unwrap();
    assert_eq!(sender.backlog_len(), 1);

    assert!(matches!(rx.try_recv(), Ok(Command::Play(_))));
    sender.flush().unwrap();
    assert_eq!(sender.backlog_len(), 0);
    assert!(matches!(rx.try_recv(), Ok(Command::HoldMusic(true))));
    assert!(rx.try_recv().is_err());
}

#[test]
fn closed_channel_reports_disconnected_on_send_and_flush() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let pick = lib.sound("card_pick").unwrap();
    let (mut sender, rx) = command_channel(1);
    sender.send(Command::Play(pick)).unwrap();
    sender.send(Command::Scene(None)).unwrap();
    assert_eq!(sender.backlog_len(), 1);

    drop(rx);
    assert_eq!(sender.flush(), Err(ChannelDisconnected));
    assert_eq!(sender.backlog_len(), 0);
    assert_eq!(sender.send(Command::Play(pick)), Err(ChannelDisconnected));
}

#[test]
fn transient_notices_keep_stream_and_callback_never_logs() {
    for kind in TRANSIENT_KINDS {
        let classified = classify_cpal_error(kind);
        assert!(classified.keeps_stream(), "{kind:?} must keep stream");
        let shared = CallbackShared::new(PlaylistState::new(0));
        let events = Arc::new(AtomicUsize::new(0));
        let subscriber = ErrorCounter {
            events: Arc::clone(&events),
        };
        tracing::subscriber::with_default(subscriber, || {
            shared.record_notice(classified, Some("transient detail"));
        });
        assert!(!shared.is_failed(), "{kind:?} must not fail");
        assert_eq!(events.load(Ordering::Relaxed), 0, "{kind:?} logged");
    }
}

#[test]
fn fatal_notices_mark_failed_with_message_and_callback_never_logs() {
    for kind in FATAL_KINDS {
        let classified = classify_cpal_error(kind);
        assert!(!classified.keeps_stream(), "{kind:?} must be fatal");
        let shared = CallbackShared::new(PlaylistState::new(0));
        let events = Arc::new(AtomicUsize::new(0));
        let subscriber = ErrorCounter {
            events: Arc::clone(&events),
        };
        tracing::subscriber::with_default(subscriber, || {
            shared.record_notice(classified, Some("device unplugged"));
            shared.record_notice(classified, Some("second ignored"));
        });
        assert!(shared.is_failed(), "{kind:?} must fail");
        assert_eq!(shared.fatal_kind(), Some(classified));
        assert_eq!(
            shared.fatal_error(),
            (classified, "device unplugged".to_owned())
        );
        assert_eq!(
            events.load(Ordering::Relaxed),
            0,
            "{kind:?} logged in callback"
        );
    }
}
