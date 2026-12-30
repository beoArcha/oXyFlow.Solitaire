//! Persistence state for [`App`](super::App): the in-memory copy of the saved game, per-game
//! assist/restart tracking, and flags that suppress repeated failure alerts until a write or read
//! succeeds again.

use std::time::Duration;

use crate::events::SharedStorage;
use crate::storage::{AssistCounters, GameId, GameRecord, SavedGame, StorageError};
use crate::view::SavedSummary;

/// The saved game, current-game restart flag, and failure-suppression flags owned by `App`.
#[derive(Default)]
pub(super) struct Saves {
    saved: Option<SavedGame>,
    writes_failed: Vec<&'static str>,
    assist_written: Option<(GameId, AssistCounters)>,
    settings_write_failed: bool,
    menu_history_read_failed: bool,
    game_restarted: bool,
}

impl Saves {
    pub(super) fn has_saved(&self) -> bool {
        self.saved.is_some()
    }

    pub(super) fn saved(&self) -> Option<&SavedGame> {
        self.saved.as_ref()
    }

    pub(super) fn set_saved(&mut self, game: Option<SavedGame>) {
        self.saved = game;
    }

    pub(super) fn take_saved(&mut self) -> Option<SavedGame> {
        self.saved.take()
    }

    /// The saved game as the Resume row names it; `None` without a save.
    pub(super) fn summary(&self) -> Option<SavedSummary> {
        self.saved.as_ref().map(|saved| SavedSummary {
            variant: saved.record.variant,
            elapsed: Duration::from_millis(saved.elapsed_ms),
            moves: saved.record.cursor,
        })
    }

    pub(super) fn is_restarted(&self) -> bool {
        self.game_restarted
    }

    pub(super) fn set_restarted(&mut self, restarted: bool) {
        self.game_restarted = restarted;
    }

    pub(super) fn settings_write_failed(&self) -> bool {
        self.settings_write_failed
    }

    /// Stores the assist counters of the running game when they differ from what is stored.
    /// Returns `true` when the caller should show a storage-error alert.
    pub(super) fn write_assist(
        &mut self,
        storage: &SharedStorage,
        id: GameId,
        now: AssistCounters,
    ) -> bool {
        let known = self
            .assist_written
            .filter(|(written, _)| *written == id)
            .map_or_else(AssistCounters::default, |(_, counters)| counters);
        if now == known {
            return false;
        }
        let result = storage.borrow_mut().record_assist(id, now);
        if result.is_ok() {
            self.assist_written = Some((id, now));
        }
        self.note_write(result, "the assist counters could not be recorded")
    }

    /// Logs a failed write once per operation until that write succeeds again. Returns `true`
    /// when the caller should show a storage-error alert.
    pub(super) fn note_write(
        &mut self,
        result: Result<(), StorageError>,
        what: &'static str,
    ) -> bool {
        match result {
            Ok(()) => {
                self.writes_failed.retain(|operation| *operation != what);
                false
            }
            Err(error) => {
                if self.writes_failed.contains(&what) {
                    return false;
                }
                self.writes_failed.push(what);
                tracing::warn!(error = &error as &dyn std::error::Error, "{what}");
                true
            }
        }
    }

    /// Tracks the first failed settings save since the last success. Returns `true` when the
    /// caller should show a storage-error alert.
    pub(super) fn note_settings_write(&mut self, result: Result<(), StorageError>) -> bool {
        let Err(error) = result else {
            self.settings_write_failed = false;
            return false;
        };
        if self.settings_write_failed {
            return false;
        }
        self.settings_write_failed = true;
        tracing::warn!(
            error = &error as &dyn std::error::Error,
            "settings could not be saved; they hold for this session"
        );
        true
    }

    /// Logs the first failed menu history read until a read succeeds again.
    pub(super) fn note_menu_history_read(
        &mut self,
        history: &Result<Vec<GameRecord>, StorageError>,
    ) {
        match history {
            Ok(_) => self.menu_history_read_failed = false,
            Err(error) => {
                if !self.menu_history_read_failed {
                    tracing::warn!(
                        error = error as &dyn std::error::Error,
                        "the game history could not be read"
                    );
                    self.menu_history_read_failed = true;
                }
            }
        }
    }
}
