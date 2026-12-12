//! Application events, observers and queued notifications.

pub mod achievements;
pub mod counters;
pub mod log;
pub mod notice;

#[cfg(test)]
mod achievements_tests;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::rc::Rc;

use oxysol_core::Variant;

pub use achievements::{
    AchievementObserver, LatestAchievement, achievement_condition_key, achievement_name_key,
    latest_earned,
};
pub use counters::{CounterObserver, counter_changes};
pub use log::LogObserver;
pub use notice::{Icon, NOTICE_DURATION, Notice, NoticeQueue};

use crate::storage::Storage;

/// Single-threaded shared storage handle passed to observers that persist updates.
pub type SharedStorage = Rc<RefCell<Box<dyn Storage>>>;

/// A domain event produced by the application when a game changes state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEvent {
    GameStarted {
        variant: Variant,
    },
    GameWon {
        variant: Variant,
        restarted: bool,
        without_help: bool,
    },
    GameRestarted {
        variant: Variant,
    },
    GameAbandoned {
        variant: Variant,
        moved: bool,
    },
}

impl AppEvent {
    /// The game variant the event belongs to.
    pub const fn variant(&self) -> Variant {
        match *self {
            Self::GameStarted { variant }
            | Self::GameWon { variant, .. }
            | Self::GameRestarted { variant }
            | Self::GameAbandoned { variant, .. } => variant,
        }
    }
}

/// Notifications produced by observers while reacting to an [`AppEvent`].
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Outbox {
    notices: Vec<Notice>,
    latest: Option<LatestAchievement>,
}

impl Outbox {
    /// Queues a notice to be shown after the event finishes dispatching.
    pub fn push_notice(&mut self, notice: Notice) {
        self.notices.push(notice);
    }

    /// Records the newest achievement earned while dispatching; a later one replaces it.
    pub fn push_latest(&mut self, latest: LatestAchievement) {
        self.latest = Some(latest);
    }

    pub(crate) fn take_notices(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.notices)
    }

    pub(crate) fn take_latest(&mut self) -> Option<LatestAchievement> {
        self.latest.take()
    }
}

/// Reacts synchronously to [`AppEvent`]s without calling other observers directly.
pub trait Observer {
    fn on_event(&mut self, event: &AppEvent, out: &mut Outbox);
}

/// Dispatches each [`AppEvent`] synchronously to registered observers in registration order.
#[derive(Default)]
pub struct Dispatcher {
    observers: Vec<Box<dyn Observer>>,
}

impl Dispatcher {
    /// An empty dispatcher with no observers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `observer` at the end of the dispatch order.
    pub fn register(&mut self, observer: Box<dyn Observer>) {
        self.observers.push(observer);
    }

    /// Calls every registered observer in order for `event`, collecting notices into `out`.
    pub fn dispatch(&mut self, event: &AppEvent, out: &mut Outbox) {
        for observer in &mut self.observers {
            observer.on_event(event, out);
        }
    }
}
