//! Domain event dispatch, transient notices, and the latest earned achievement for
//! [`App`](super::App).

use crate::clock::Instant;
#[cfg(test)]
use crate::events::Observer;
use crate::events::{AppEvent, Dispatcher, LatestAchievement, Notice, NoticeQueue, Outbox};

/// Event dispatcher, pending events, active notice queue, and corner achievement owned by `App`.
pub(super) struct Events {
    dispatcher: Dispatcher,
    pending: Vec<AppEvent>,
    notices: NoticeQueue,
    latest_achievement: Option<LatestAchievement>,
}

impl Events {
    pub(super) fn new(dispatcher: Dispatcher) -> Self {
        Self {
            dispatcher,
            pending: Vec::new(),
            notices: NoticeQueue::default(),
            latest_achievement: None,
        }
    }

    pub(super) fn emit(&mut self, event: AppEvent) {
        self.pending.push(event);
    }

    pub(super) fn dispatch(&mut self, now: Instant) {
        let events = std::mem::take(&mut self.pending);
        if events.is_empty() {
            return;
        }
        let mut outbox = Outbox::default();
        for event in &events {
            self.dispatcher.dispatch(event, &mut outbox);
        }
        for notice in outbox.take_notices() {
            self.notices.push(notice, now);
        }
        if let Some(latest) = outbox.take_latest() {
            self.latest_achievement = Some(latest);
        }
    }

    pub(super) fn push_notice(&mut self, notice: Notice, now: Instant) {
        self.notices.push(notice, now);
    }

    pub(super) fn advance(&mut self, now: Instant) {
        self.notices.advance(now);
    }

    pub(super) fn current_notice(&self) -> Option<&Notice> {
        self.notices.current()
    }

    pub(super) fn latest_achievement(&self) -> Option<&LatestAchievement> {
        self.latest_achievement.as_ref()
    }

    pub(super) fn set_latest_achievement(&mut self, latest: Option<LatestAchievement>) {
        self.latest_achievement = latest;
    }

    #[cfg(test)]
    pub(super) fn register_observer(&mut self, observer: Box<dyn Observer>) {
        self.dispatcher.register(observer);
    }
}
