//! Capturing `tracing` events in unit tests, including their fields and error cause chains.

use std::error::Error;
use std::sync::{Arc, Mutex, OnceLock};

use tracing::field::{Field, Visit};
use tracing::subscriber::Interest;
use tracing::{Dispatch, Level, Metadata, span};

/// One captured `tracing` event with its level, message, fields and `error` source chain.
#[derive(Debug, Clone)]
pub struct LogEvent {
    pub level: Level,
    pub message: String,
    pub fields: Vec<(String, String)>,
    pub error_chain: Vec<String>,
}

impl LogEvent {
    /// The recorded value of field `name`, if present.
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

#[derive(Default)]
struct Capture {
    events: Arc<Mutex<Vec<LogEvent>>>,
}

struct EventVisitor {
    event: LogEvent,
}

impl EventVisitor {
    fn record_value(&mut self, field: &Field, value: String) {
        if field.name() == "message" {
            self.event.message = value;
        } else {
            self.event.fields.push((field.name().to_owned(), value));
        }
    }
}

impl Visit for EventVisitor {
    fn record_error(&mut self, field: &Field, value: &(dyn Error + 'static)) {
        if field.name() == "error" {
            let mut current: Option<&dyn Error> = Some(value);
            while let Some(err) = current {
                self.event.error_chain.push(err.to_string());
                current = err.source();
            }
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.record_value(field, format!("{value:?}"));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.record_value(field, value.to_owned());
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.record_value(field, value.to_string());
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.record_value(field, value.to_string());
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.record_value(field, value.to_string());
    }
}

impl tracing::Subscriber for Capture {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _span: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }

    fn record(&self, _span: &span::Id, _values: &span::Record<'_>) {}

    fn record_follows_from(&self, _span: &span::Id, _follows: &span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut visitor = EventVisitor {
            event: LogEvent {
                level: *event.metadata().level(),
                message: String::new(),
                fields: Vec::new(),
                error_chain: Vec::new(),
            },
        };
        event.record(&mut visitor);
        if let Ok(mut guard) = self.events.lock() {
            guard.push(visitor.event);
        }
    }

    fn enter(&self, _span: &span::Id) {}

    fn exit(&self, _span: &span::Id) {}
}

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

/// Runs `f` with a thread-local subscriber that records every emitted `tracing` event.
pub fn capture_logs(f: impl FnOnce()) -> Vec<LogEvent> {
    pin_callsite_interest();
    let events = Arc::new(Mutex::new(Vec::new()));
    let subscriber = Capture {
        events: Arc::clone(&events),
    };
    tracing::subscriber::with_default(subscriber, f);
    events.lock().map(|guard| guard.clone()).unwrap_or_default()
}
