use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use oxysol_core::{DrawCount, FreeCellRules, Variant};
use tracing::Level;

use super::*;
use crate::test_support::capture_logs;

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
        notice: Notice::new(ICON_A, "board.status.seed_copied").with_arg("deal", "7"),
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
    let first = Notice::new(ICON_A, "board.status.seed_copied").with_arg("deal", "1");
    let second = Notice::new(ICON_B, "board.status.seed_copied").with_arg("deal", "2");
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
    let recorded = capture_logs(|| {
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
    let debugs: Vec<_> = recorded
        .iter()
        .filter(|event| event.level == Level::DEBUG)
        .collect();
    let infos: Vec<_> = recorded
        .iter()
        .filter(|event| event.level == Level::INFO)
        .collect();
    assert_eq!(debugs.len(), 4, "{debugs:?}");
    assert_eq!(infos.len(), 1, "{infos:?}");
}
