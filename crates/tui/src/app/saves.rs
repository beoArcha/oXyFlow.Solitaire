//! Persistence state for [`App`](super::App): every waiting unfinished deal (newest save
//! first), per-game assist/restart tracking, and flags that suppress repeated failure alerts
//! until a write or read succeeds again.

use std::time::Duration;

use oxysol_core::Variant;

use crate::events::SharedStorage;
use crate::storage::{AssistCounters, GameId, GameRecord, SavedGame, StorageError};
use crate::view::SavedSummary;

/// All waiting saved games, current-game restart flag, and failure-suppression flags owned by
/// `App`.
#[derive(Default)]
pub(super) struct Saves {
    /// Unfinished deals ordered newest save first.
    saved_games: Vec<SavedGame>,
    /// Variants of `saved_games`, kept in sync so `ViewCtx::waiting_games` borrows with no copy.
    waiting: Vec<Variant>,
    writes_failed: Vec<&'static str>,
    assist_written: Option<(GameId, AssistCounters)>,
    settings_write_failed: bool,
    menu_history_read_failed: bool,
    saved_read_failed: bool,
    saved_corrupt_logged: bool,
    game_restarted: bool,
    finished_id: Option<GameId>,
}

impl Saves {
    pub(super) fn has_saved(&self) -> bool {
        !self.saved_games.is_empty()
    }

    /// The most recently saved unfinished deal, if any.
    pub(super) fn saved(&self) -> Option<&SavedGame> {
        self.saved_games.first()
    }

    /// The unfinished deal waiting for `variant`, if any.
    pub(super) fn saved_for(&self, variant: Variant) -> Option<&SavedGame> {
        self.saved_games
            .iter()
            .find(|game| game.record.variant == variant)
    }

    pub(super) fn waiting_variants(&self) -> &[Variant] {
        &self.waiting
    }

    /// Replaces the tracked waiting deals (ordered newest save first).
    pub(super) fn replace_all(&mut self, games: Vec<SavedGame>) {
        self.saved_games = games;
        self.sync_waiting();
    }

    /// Inserts or updates `game` and moves it to the front as the most recently saved deal,
    /// unless a newer deal (`id` above `game.id`) already holds that variant's slot.
    pub(super) fn upsert(&mut self, game: SavedGame) {
        let variant = game.record.variant;
        if self
            .saved_for(variant)
            .is_some_and(|existing| game.id.0 < existing.id.0)
        {
            return;
        }
        self.saved_games
            .retain(|existing| existing.record.variant != variant);
        self.saved_games.insert(0, game);
        self.sync_waiting();
    }

    /// Removes the waiting deal of `variant` only when its `GameId` matches `id`.
    pub(super) fn remove_if_id(&mut self, variant: Variant, id: GameId) -> Option<SavedGame> {
        let pos = self
            .saved_games
            .iter()
            .position(|game| game.record.variant == variant && game.id == id)?;
        let removed = self.saved_games.remove(pos);
        self.sync_waiting();
        Some(removed)
    }

    /// Records `id` as finished and returns `true` the first time it is called for that game.
    pub(super) fn mark_finished(&mut self, id: GameId) -> bool {
        if self.finished_id == Some(id) {
            return false;
        }
        self.finished_id = Some(id);
        true
    }

    pub(super) fn clear_finished(&mut self) {
        self.finished_id = None;
    }

    /// Removes only the waiting deal of `variant`, keeping every other game.
    pub(super) fn remove_variant(&mut self, variant: Variant) -> Option<SavedGame> {
        let pos = self
            .saved_games
            .iter()
            .position(|game| game.record.variant == variant)?;
        let removed = self.saved_games.remove(pos);
        self.sync_waiting();
        Some(removed)
    }

    /// Removes only the most recently saved waiting deal, keeping every other game.
    pub(super) fn remove_latest(&mut self) -> Option<SavedGame> {
        if self.saved_games.is_empty() {
            return None;
        }
        let removed = self.saved_games.remove(0);
        self.sync_waiting();
        Some(removed)
    }

    /// The most recently saved game as the Resume row names it; `None` without a save.
    pub(super) fn summary(&self) -> Option<SavedSummary> {
        self.saved().map(|saved| SavedSummary {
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

    /// Reloads all waiting deals from `storage`. A transient read error leaves the in-memory list
    /// intact and logs once until a read succeeds again; a single damaged row is skipped and
    /// logged once without hiding valid deals.
    pub(super) fn refresh_from_storage(&mut self, storage: &SharedStorage) {
        match storage.borrow().saved_games() {
            Ok(entries) => self.ingest_refreshed(entries),
            Err(error) => self.note_refresh_error(error),
        }
    }

    fn ingest_refreshed(&mut self, entries: Vec<crate::storage::StoredGame>) {
        self.saved_read_failed = false;
        let mut valid = Vec::with_capacity(entries.len());
        let mut saw_corrupt = false;
        for entry in entries {
            match entry.game {
                Ok(game) => valid.push(game),
                Err(error) => {
                    saw_corrupt = true;
                    self.note_corrupt_waiting(error);
                }
            }
        }
        if !saw_corrupt {
            self.saved_corrupt_logged = false;
        }
        self.replace_all(valid);
    }

    fn note_corrupt_waiting(&mut self, error: StorageError) {
        if self.saved_corrupt_logged {
            return;
        }
        tracing::warn!(
            error = &error as &dyn std::error::Error,
            "a waiting saved game could not be read; skipping it"
        );
        self.saved_corrupt_logged = true;
    }

    fn note_refresh_error(&mut self, error: StorageError) {
        if self.saved_read_failed {
            return;
        }
        tracing::warn!(
            error = &error as &dyn std::error::Error,
            "the saved games could not be refreshed"
        );
        self.saved_read_failed = true;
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

    fn sync_waiting(&mut self) {
        self.waiting = self
            .saved_games
            .iter()
            .map(|game| game.record.variant)
            .collect();
    }
}
