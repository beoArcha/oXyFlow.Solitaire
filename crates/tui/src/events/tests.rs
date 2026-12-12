use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use oxysol_core::{DrawCount, FreeCellRules, Variant};
use tracing::field::{Field, Visit};
use tracing::span;
use tracing::{Level, Metadata};

use super::*;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const ICON_A: Icon = Icon::new("☺", ":)");
const ICON_B: Icon = Icon::new("☼", "*");

struct OrderSpy {
    label: &'static str,
    log: Rc<RefCell<Vec<(&'static str, AppEvent)>>>,
}

impl Observer for OrderSpy {
    fn on_event(&mut self, event: &AppEvent, _out: &mut Outbox) {
        self.log.borrow_mut().push((self.label, *event));
    }
}

struct NoticeEmitter {
    notice: Notice,
    seen_inside: Rc<RefCell<Option<Option<Notice>>>>,
    queue: Rc<RefCell<NoticeQueue>>,
}

impl Observer for NoticeEmitter {
    fn on_event(&mut self, _event: &AppEvent, out: &mut Outbox) {
        out.push_notice(self.notice.clone());
        *self.seen_inside.borrow_mut() = Some(self.queue.borrow().current().cloned());
    }
}

#[derive(Default)]
pub(super) struct LogCapture {
    pub(super) entries: Arc<Mutex<Vec<(Level, String)>>>,
}

struct MessageVisitor(String);

impl Visit for MessageVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

impl tracing::Subscriber for LogCapture {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _span: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }

    fn record(&self, _span: &span::Id, _values: &span::Record<'_>) {}

    fn record_follows_from(&self, _span: &span::Id, _follows: &span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut visitor = MessageVisitor(String::new());
        event.record(&mut visitor);
        if let Ok(mut guard) = self.entries.lock() {
            guard.push((*event.metadata().level(), visitor.0));
        }
    }

    fn enter(&self, _span: &span::Id) {}

    fn exit(&self, _span: &span::Id) {}
}

#[test]
fn observers_run_in_registration_order() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut dispatcher = Dispatcher::new();
    dispatcher.register(Box::new(OrderSpy {
        label: "first",
        log: Rc::clone(&seen),
    }));
    dispatcher.register(Box::new(OrderSpy {
        label: "second",
        log: Rc::clone(&seen),
    }));
    let event = AppEvent::GameStarted { variant: KLONDIKE };
    let mut out = Outbox::default();
    dispatcher.dispatch(&event, &mut out);
    assert_eq!(*seen.borrow(), vec![("first", event), ("second", event)]);
}

#[test]
fn notice_is_not_shown_inside_observer_on_event() {
    let seen_inside = Rc::new(RefCell::new(None));
    let queue = Rc::new(RefCell::new(NoticeQueue::default()));
    let mut dispatcher = Dispatcher::new();
    dispatcher.register(Box::new(NoticeEmitter {
        notice: Notice::new(ICON_A, "board.status.seed_copied").with_arg("seed", "7"),
        seen_inside: Rc::clone(&seen_inside),
        queue: Rc::clone(&queue),
    }));
    let now = Instant::now();
    let mut out = Outbox::default();
    dispatcher.dispatch(&AppEvent::GameStarted { variant: KLONDIKE }, &mut out);
    assert_eq!(*seen_inside.borrow(), Some(None));
    for notice in out.take_notices() {
        queue.borrow_mut().push(notice, now);
    }
    assert!(queue.borrow().current().is_some());
}

#[test]
fn two_notices_show_in_order_and_end_after_their_duration() {
    let start = Instant::now();
    let mut queue = NoticeQueue::default();
    let first = Notice::new(ICON_A, "board.status.seed_copied").with_arg("seed", "1");
    let second = Notice::new(ICON_B, "board.status.seed_copied").with_arg("seed", "2");
    queue.push(first.clone(), start);
    queue.push(second.clone(), start);
    assert_eq!(queue.current(), Some(&first));

    queue.advance(start + NOTICE_DURATION - Duration::from_millis(1));
    assert_eq!(queue.current(), Some(&first));

    queue.advance(start + NOTICE_DURATION);
    assert_eq!(queue.current(), Some(&second));

    queue.advance(start + NOTICE_DURATION + NOTICE_DURATION - Duration::from_millis(1));
    assert_eq!(queue.current(), Some(&second));

    queue.advance(start + NOTICE_DURATION + NOTICE_DURATION);
    assert_eq!(queue.current(), None);
}

#[test]
fn log_observer_writes_one_debug_line_per_event_and_info_when_notice_shown() {
    let entries = Arc::new(Mutex::new(Vec::new()));
    let subscriber = LogCapture {
        entries: Arc::clone(&entries),
    };
    tracing::subscriber::with_default(subscriber, || {
        tracing::callsite::rebuild_interest_cache();
        let mut dispatcher = Dispatcher::new();
        dispatcher.register(Box::new(LogObserver));
        let mut out = Outbox::default();
        let events = [
            AppEvent::GameStarted { variant: KLONDIKE },
            AppEvent::GameRestarted { variant: KLONDIKE },
            AppEvent::GameWon {
                variant: KLONDIKE,
                restarted: true,
                without_help: false,
            },
            AppEvent::GameAbandoned {
                variant: Variant::FreeCell(FreeCellRules::Classic),
                moved: true,
            },
        ];
        for event in &events {
            dispatcher.dispatch(event, &mut out);
        }
        let mut queue = NoticeQueue::default();
        queue.push(
            Notice::new(ICON_A, "board.status.restarted"),
            Instant::now(),
        );
    });
    let recorded = entries.lock().expect("lock log entries").clone();
    let debugs: Vec<_> = recorded
        .iter()
        .filter(|(level, _)| *level == Level::DEBUG)
        .collect();
    let infos: Vec<_> = recorded
        .iter()
        .filter(|(level, _)| *level == Level::INFO)
        .collect();
    assert_eq!(debugs.len(), 4, "{debugs:?}");
    assert_eq!(infos.len(), 1, "{infos:?}");
}
