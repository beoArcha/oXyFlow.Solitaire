//! Achievement observer: evaluates the registry against updated counters, persists newly earned
//! achievements and queues one notification per new unlock.

use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use oxysol_core::achievements::{check, find, ids};

use super::counters::counter_changes;
use super::{AppEvent, Icon, Notice, Observer, Outbox, SharedStorage};
use crate::i18n::t;
use crate::storage::StorageError;

/// Localization key of the display name for a built-in achievement identifier.
pub fn achievement_name_key(id: &str) -> Option<&'static str> {
    match id {
        ids::FIRST_GAME => Some("achievements.item.first_game.name"),
        ids::FIRST_WIN => Some("achievements.item.first_win.name"),
        ids::FIRST_RESTART => Some("achievements.item.first_restart.name"),
        ids::WIN_AFTER_RESTART => Some("achievements.item.win_after_restart.name"),
        ids::TEN_WINS => Some("achievements.item.ten_wins.name"),
        _ => None,
    }
}

/// Localization key of the unlock condition for a built-in achievement identifier.
pub fn achievement_condition_key(id: &str) -> Option<&'static str> {
    match id {
        ids::FIRST_GAME => Some("achievements.item.first_game.condition"),
        ids::FIRST_WIN => Some("achievements.item.first_win.condition"),
        ids::FIRST_RESTART => Some("achievements.item.first_restart.condition"),
        ids::WIN_AFTER_RESTART => Some("achievements.item.win_after_restart.condition"),
        ids::TEN_WINS => Some("achievements.item.ten_wins.condition"),
        _ => None,
    }
}

fn system_unix_ms() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
        Err(earlier) => {
            let ms = i64::try_from(earlier.duration().as_millis()).unwrap_or(i64::MAX);
            -ms
        }
    }
}

fn achievement_notice(id: &'static str) -> Option<Notice> {
    let entry = find(id)?;
    let icon = Icon::new(entry.icon.unicode, entry.icon.ascii);
    let name = achievement_name_key(id).map_or_else(|| id.to_owned(), |key| t(key).into_owned());
    Some(Notice::new(icon, "achievements.notice.earned").with_arg("name", name))
}

/// Checks the achievement registry after counter updates, records newly earned achievements and
/// queues one notice per unlock.
pub struct AchievementObserver {
    storage: SharedStorage,
    clock: Box<dyn FnMut() -> i64>,
    earned: Option<BTreeSet<String>>,
    error_logged: bool,
}

impl AchievementObserver {
    /// Creates an observer using `storage` and the system wall clock for earned timestamps.
    pub fn new(storage: SharedStorage) -> Self {
        Self::with_clock(storage, Box::new(system_unix_ms))
    }

    /// Creates an observer with an explicit Unix-millisecond clock for tests.
    pub fn with_clock(storage: SharedStorage, clock: Box<dyn FnMut() -> i64>) -> Self {
        Self {
            storage,
            clock,
            earned: None,
            error_logged: false,
        }
    }

    fn note_error(&mut self, error: &StorageError, message: &'static str) {
        if !self.error_logged {
            self.error_logged = true;
            tracing::warn!(%error, "{message}");
        }
    }

    fn ensure_earned(&mut self) -> bool {
        if self.earned.is_some() {
            return true;
        }
        let result = self.storage.borrow().earned_achievements();
        match result {
            Ok(list) => {
                self.earned = Some(list.into_iter().map(|entry| entry.id).collect());
                true
            }
            Err(error) => {
                self.note_error(&error, "earned achievements could not be read");
                false
            }
        }
    }

    fn record_one(&mut self, id: &'static str, timestamp: i64, out: &mut Outbox) {
        let result = self.storage.borrow_mut().record_achievement(id, timestamp);
        match result {
            Ok(newly_recorded) => {
                if let Some(earned) = self.earned.as_mut() {
                    earned.insert(id.to_owned());
                }
                if newly_recorded {
                    tracing::info!(id, "achievement earned");
                    if let Some(notice) = achievement_notice(id) {
                        out.push_notice(notice);
                    }
                }
            }
            Err(error) => {
                self.note_error(&error, "earned achievement could not be recorded");
            }
        }
    }
}

impl Observer for AchievementObserver {
    fn on_event(&mut self, event: &AppEvent, out: &mut Outbox) {
        if counter_changes(event).is_empty() || !self.ensure_earned() {
            return;
        }
        let counters_result = self.storage.borrow().counters();
        let counters = match counters_result {
            Ok(counters) => counters,
            Err(error) => {
                self.note_error(&error, "achievement counters could not be read");
                return;
            }
        };
        let newly_earned = {
            let Some(earned) = self.earned.as_ref() else {
                return;
            };
            check(&counters, earned)
        };
        if newly_earned.is_empty() {
            return;
        }
        let timestamp = (self.clock)();
        for id in newly_earned {
            self.record_one(id, timestamp, out);
        }
    }
}
