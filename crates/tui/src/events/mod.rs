//! Application events, observers and queued notifications.

pub mod log;
pub mod notice;

#[cfg(test)]
mod tests;

use oxysol_core::Variant;

pub use log::LogObserver;
pub use notice::{Icon, NOTICE_DURATION, Notice, NoticeQueue};

/// A domain event produced by the application when a game changes state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEvent {
    GameStarted { variant: Variant },
    GameWon { variant: Variant, restarted: bool },
    GameRestarted { variant: Variant },
    GameAbandoned { variant: Variant, moved: bool },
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
}

impl Outbox {
    /// Queues a notice to be shown after the event finishes dispatching.
    pub fn push_notice(&mut self, notice: Notice) {
        self.notices.push(notice);
    }

    pub(crate) fn take_notices(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.notices)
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
