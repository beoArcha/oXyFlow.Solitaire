//! Achievement observer: evaluates the registry against updated counters, persists newly earned
//! achievements and queues one notification per new unlock.

use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use oxysol_core::achievements::{AchievementIcon, REGISTRY, check, find};

use super::counters::counter_changes;
use super::{AppEvent, Icon, Notice, Observer, Outbox, SharedStorage};
use crate::glyphs::Glyphs;
use crate::i18n::t;
use crate::storage::{EarnedAchievement, StorageError};

/// The part of a localization key that every achievement shares.
const ACHIEVEMENT_PREFIX: &str = "achievements.item.";

/// The part of an achievement key that names the achievement.
const NAME_SUFFIX: &str = ".name";

/// The part of an achievement key that states the condition to earn it.
const CONDITION_SUFFIX: &str = ".condition";

fn key_with_suffix(id: &str, suffix: &str) -> Option<String> {
    find(id).map(|entry| format!("{ACHIEVEMENT_PREFIX}{}{suffix}", entry.id()))
}

/// Localization key of the display name for a built-in achievement identifier; `None` for an
/// identifier this build does not know.
pub fn achievement_name_key(id: &str) -> Option<String> {
    key_with_suffix(id, NAME_SUFFIX)
}

/// Localization key of the unlock condition for a built-in achievement identifier; `None` for an
/// identifier this build does not know.
pub fn achievement_condition_key(id: &str) -> Option<String> {
    key_with_suffix(id, CONDITION_SUFFIX)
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

/// The latest earned achievement of this build: its identifier and icon. The name is resolved
/// through localization when drawn, so a language change needs no new value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatestAchievement {
    pub id: &'static str,
    pub icon: Icon,
}

impl LatestAchievement {
    /// The corner text: the icon in `glyphs` mode, a space, and the localized name.
    pub fn text(&self, glyphs: &Glyphs) -> String {
        let icon = glyphs.achievement_icon(AchievementIcon {
            unicode: self.icon.unicode,
            ascii: self.icon.ascii,
        });
        let name = achievement_name_key(self.id)
            .map_or_else(|| self.id.to_owned(), |key| t(&key).into_owned());
        format!("{icon} {name}")
    }
}

/// The newest of `earned` among the achievements this build knows: the greatest `earned_at_ms`,
/// on a tie the later one in [`REGISTRY`]. Unknown identifiers are skipped.
pub fn latest_earned(earned: &[EarnedAchievement]) -> Option<LatestAchievement> {
    let mut latest: Option<(i64, usize, LatestAchievement)> = None;
    for (index, entry) in REGISTRY.iter().enumerate() {
        let Some(record) = earned.iter().find(|record| record.id == entry.id()) else {
            continue;
        };
        let candidate = (
            record.earned_at_ms,
            index,
            LatestAchievement {
                id: entry.id(),
                icon: Icon::new(entry.icon.unicode, entry.icon.ascii),
            },
        );
        if latest
            .as_ref()
            .is_none_or(|(at, seen, _)| (candidate.0, candidate.1) > (*at, *seen))
        {
            latest = Some(candidate);
        }
    }
    latest.map(|(_, _, achievement)| achievement)
}

fn achievement_notice(id: &'static str) -> Option<Notice> {
    let entry = find(id)?;
    let icon = Icon::new(entry.icon.unicode, entry.icon.ascii);
    let name = achievement_name_key(id).map_or_else(|| id.to_owned(), |key| t(&key).into_owned());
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
                    if let Some(entry) = find(id) {
                        out.push_latest(LatestAchievement {
                            id,
                            icon: Icon::new(entry.icon.unicode, entry.icon.ascii),
                        });
                    }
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
