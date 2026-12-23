//! Counter observer: maps each [`AppEvent`] to counter updates and applies them through storage.

use oxysol_core::achievements::{CounterChange, keys, started_key, won_key};

use super::{AppEvent, Observer, Outbox, SharedStorage};

/// Maps one [`AppEvent`] to the counter changes it produces, in transaction order.
pub fn counter_changes(event: &AppEvent) -> Vec<CounterChange> {
    match *event {
        AppEvent::GameStarted { variant } => vec![
            CounterChange::add_one(keys::GAMES_STARTED),
            CounterChange::add_one(started_key(variant)),
        ],
        AppEvent::GameWon {
            variant,
            restarted,
            without_help,
        } => {
            let mut changes = vec![
                CounterChange::add_one(keys::WINS),
                CounterChange::add_one(won_key(variant)),
                CounterChange::add_one(keys::WIN_STREAK),
                CounterChange::keep_max_of(keys::BEST_WIN_STREAK, keys::WIN_STREAK),
            ];
            if restarted {
                changes.push(CounterChange::add_one(keys::WINS_AFTER_RESTART));
            }
            if without_help {
                changes.push(CounterChange::add_one(keys::WINS_WITHOUT_HELP));
            }
            changes
        }
        AppEvent::GameRestarted { .. } => vec![CounterChange::add_one(keys::RESTARTS)],
        AppEvent::GameAbandoned { moved: true, .. } => {
            vec![CounterChange::set_zero(keys::WIN_STREAK)]
        }
        AppEvent::GameAbandoned { moved: false, .. } => Vec::new(),
    }
}

/// Applies counter changes for every game event through [`Storage`](crate::storage::Storage).
pub struct CounterObserver {
    storage: SharedStorage,
    error_logged: bool,
}

impl CounterObserver {
    /// Creates an observer that writes counter updates to `storage`.
    pub fn new(storage: SharedStorage) -> Self {
        Self {
            storage,
            error_logged: false,
        }
    }
}

impl Observer for CounterObserver {
    fn on_event(&mut self, event: &AppEvent, _out: &mut Outbox) {
        let changes = counter_changes(event);
        if changes.is_empty() {
            return;
        }
        if let Err(error) = self.storage.borrow_mut().apply_counters(&changes)
            && !self.error_logged
        {
            self.error_logged = true;
            tracing::warn!(
                error = &error as &dyn std::error::Error,
                "achievement counters could not be updated"
            );
        }
    }
}
