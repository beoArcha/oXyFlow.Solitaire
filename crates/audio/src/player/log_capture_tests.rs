//! One global subscriber that records per thread. A scoped subscriber is not enough in a parallel
//! test run: another thread can register a callsite first and cache it as disabled.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::sync::Once;

use tracing::{Level, Metadata, span};

thread_local! {
    static EVENTS: RefCell<Vec<(Level, String)>> = const { RefCell::new(Vec::new()) };
}

struct Capture;

impl tracing::Subscriber for Capture {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= Level::TRACE
    }

    fn new_span(&self, _span: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }

    fn record(&self, _span: &span::Id, _values: &span::Record<'_>) {}

    fn record_follows_from(&self, _span: &span::Id, _follows: &span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut text = MessageVisitor(String::new());
        event.record(&mut text);
        EVENTS.with_borrow_mut(|events| events.push((*event.metadata().level(), text.0)));
    }

    fn enter(&self, _span: &span::Id) {}

    fn exit(&self, _span: &span::Id) {}
}

struct MessageVisitor(String);

impl tracing::field::Visit for MessageVisitor {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        write!(self.0, "{}={value:?} ", field.name()).expect("writing to a string");
    }
}

/// Starts recording the events of the calling thread from nothing.
pub(super) fn start() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        tracing::subscriber::set_global_default(Capture).expect("no other global subscriber");
    });
    EVENTS.with_borrow_mut(Vec::clear);
}

pub(super) fn messages(level: Level) -> Vec<String> {
    EVENTS.with_borrow(|events| {
        events
            .iter()
            .filter(|(recorded, _)| *recorded == level)
            .map(|(_, text)| text.clone())
            .collect()
    })
}
