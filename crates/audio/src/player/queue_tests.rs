use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use cpal::ErrorKind;
use tracing::Level;

use super::device::classify_cpal_error;
use super::queue::{CallbackProcessor, QUEUE_CAPACITY, command_channel};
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
fn full_queue_never_loses_last_configure_scene_or_stop() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let in_game = lib.tag("in-game").unwrap();
    let main_menu = lib.tag("main-menu").unwrap();
    let board = lib.tag("board").unwrap();
    let win_tag = lib.tag("win").unwrap();
    let pick = lib.sound("card_pick").unwrap();
    let drum = lib.sound("drum_roll_1").unwrap();

    let (mut sender, rx, mailbox) = command_channel(QUEUE_CAPACITY, 1);
    let shared = Arc::new(CallbackShared::new(PlaylistState::new(7)));
    let mut engine = Engine::new(Arc::clone(&lib), 7);
    let init_mix = lib.mix(&settings_with("default", 100, true, &[]));
    engine.apply(Command::Configure(init_mix));
    engine.apply(Command::Play(drum));
    engine.apply(Command::Play(pick));
    let mut processor = CallbackProcessor::new(engine, rx, mailbox, Arc::clone(&shared));

    for _ in 0..QUEUE_CAPACITY {
        sender.send(Command::Play(pick));
    }

    let first_mix = lib.mix(&settings_with("default", 50, true, &[]));
    let final_mix = lib.mix(&settings_with("retro", 0, true, &[]));
    sender.send(Command::Configure(first_mix));
    sender.send(Command::Scene(Some(in_game)));
    sender.send(Command::Stop(board));
    sender.send(Command::Stop(win_tag));
    sender.send(Command::Configure(final_mix));
    sender.send(Command::Scene(Some(main_menu)));
    sender.send(Command::Play(pick));

    let mut buf = [0.0_f32; 512];
    processor.render(&mut buf);

    assert!(shared.is_silent());
    assert!(!processor.engine().is_win_playing());
    assert!(matches!(
        processor.engine().current_music(),
        Some("menu_1" | "menu_2")
    ));
}

#[test]
fn full_queue_preserves_causal_order_when_channel_partially_drains() {
    let bundle = TestBundle::new();
    let lib = Arc::new(load_bundle(&bundle));
    let board = lib.tag("board").unwrap();
    let in_game = lib.tag("in-game").unwrap();
    let pick = lib.sound("card_pick").unwrap();

    let (mut sender, rx, mailbox) = command_channel(2, 1);
    let shared = Arc::new(CallbackShared::new(PlaylistState::new(1)));
    let mut engine = Engine::new(Arc::clone(&lib), 1);
    let active_mix = lib.mix(&settings_with("default", 100, true, &[]));
    engine.apply(Command::Configure(active_mix));
    let mut processor = CallbackProcessor::new(engine, rx, mailbox, Arc::clone(&shared));

    sender.send(Command::Scene(Some(in_game)));
    sender.send(Command::Play(pick));
    sender.send(Command::Stop(board));

    let _ = processor.engine().is_silent();
    let mut buf = [0.0_f32; 64];
    processor.render(&mut buf);
    assert!(!shared.is_silent());

    sender.send(Command::Play(pick));
    sender.send(Command::Play(pick));
    sender.send(Command::Stop(board));
    sender.send(Command::Scene(None));
    processor.process_commands();

    assert_eq!(processor.engine().current_music(), None);
    let mut silence = [0.0_f32; RATE as usize / 2];
    processor.render(&mut silence);
    assert!(shared.is_silent());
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
            shared.record_notice(classified);
        });
        assert!(!shared.is_failed(), "{kind:?} must not fail");
        assert_eq!(events.load(Ordering::Relaxed), 0, "{kind:?} logged");
    }
}

#[test]
fn fatal_notices_mark_failed_and_callback_never_logs() {
    for kind in FATAL_KINDS {
        let classified = classify_cpal_error(kind);
        assert!(!classified.keeps_stream(), "{kind:?} must be fatal");
        let shared = CallbackShared::new(PlaylistState::new(0));
        let events = Arc::new(AtomicUsize::new(0));
        let subscriber = ErrorCounter {
            events: Arc::clone(&events),
        };
        tracing::subscriber::with_default(subscriber, || {
            shared.record_notice(classified);
            shared.record_notice(classified);
        });
        assert!(shared.is_failed(), "{kind:?} must fail");
        assert_eq!(shared.fatal_kind(), Some(classified));
        assert_eq!(
            events.load(Ordering::Relaxed),
            0,
            "{kind:?} logged in callback"
        );
    }
}
