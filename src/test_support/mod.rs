//! Capturing `tracing` output in unit tests.

use std::io;
use std::sync::{Arc, Mutex, OnceLock};

use tracing::subscriber::Interest;
use tracing::{Dispatch, Level, Metadata, span};

/// A subscriber that never records events but keeps their callsites eligible for later captures.
struct InterestSentinel;

impl tracing::Subscriber for InterestSentinel {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        false
    }

    fn register_callsite(&self, _metadata: &Metadata<'_>) -> Interest {
        Interest::sometimes()
    }

    fn new_span(&self, _span: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }

    fn record(&self, _span: &span::Id, _values: &span::Record<'_>) {}

    fn record_follows_from(&self, _span: &span::Id, _follows: &span::Id) {}

    fn event(&self, _event: &tracing::Event<'_>) {}

    fn enter(&self, _span: &span::Id) {}

    fn exit(&self, _span: &span::Id) {}
}

/// Closes a race between a capture and the other test threads. `tracing-core` caches for the whole
/// process whether a log call interests anyone, and while it knows only one dispatcher it asks just
/// the current thread. A thread without a subscriber then answers "never", and the capture loses
/// the event. With two dispatchers that live as long as the process it always asks them all.
fn pin_callsite_interest() {
    static SENTINELS: OnceLock<[Dispatch; 2]> = OnceLock::new();
    SENTINELS.get_or_init(|| {
        [
            Dispatch::new(InterestSentinel),
            Dispatch::new(InterestSentinel),
        ]
    });
}

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl io::Write for LogBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if let Ok(mut guard) = self.0.lock() {
            guard.extend_from_slice(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogBuffer {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// Runs `f` with a thread-local subscriber that writes formatted events into a buffer up to
/// `level`, and returns the captured text.
pub fn capture_logs(level: Level, f: impl FnOnce()) -> String {
    pin_callsite_interest();
    let buffer = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buffer.clone())
        .with_ansi(false)
        .with_max_level(level)
        .finish();
    tracing::subscriber::with_default(subscriber, f);
    let bytes = buffer
        .0
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}
