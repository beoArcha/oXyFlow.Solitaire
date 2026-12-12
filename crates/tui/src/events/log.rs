//! Structured logging for application events and shown notifications.

use super::{AppEvent, Notice, Observer, Outbox};

/// Logs every [`AppEvent`] at `debug` without personal data.
#[derive(Debug, Default, Clone, Copy)]
pub struct LogObserver;

impl Observer for LogObserver {
    fn on_event(&mut self, event: &AppEvent, _out: &mut Outbox) {
        match *event {
            AppEvent::GameStarted { variant } => {
                tracing::debug!(?variant, "game started");
            }
            AppEvent::GameWon {
                variant,
                restarted,
                without_help,
            } => {
                tracing::debug!(?variant, restarted, without_help, "game won");
            }
            AppEvent::GameRestarted { variant } => {
                tracing::debug!(?variant, "game restarted");
            }
            AppEvent::GameAbandoned { variant, moved } => {
                tracing::debug!(?variant, moved, "game abandoned");
            }
        }
    }
}

/// Logs that a queued notice became visible, without personal data.
pub fn notice_shown(notice: &Notice) {
    tracing::info!(key = notice.key, "notice shown");
}
