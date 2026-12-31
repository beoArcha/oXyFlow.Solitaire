//! What a start reads from the storage: the settings and all waiting saved games.

use oxysol_core::Variant;
use oxysol_core::achievements::Counters;

use crate::app::{App, Modal};
use crate::settings::Settings;
use crate::storage::{GameId, StorageError, StoredGame};

impl App {
    /// Loads the settings and all waiting saved games. A start without stored settings stores the
    /// ones it begins with, so a new player's next start is not taken for an upgrade.
    pub(super) fn load_stored_state(&mut self) {
        let mut without_settings = false;
        let settings_result = self.services.storage.borrow().load_settings();
        match settings_result {
            Ok(Some(stored)) => {
                self.settings = Settings {
                    locale: stored.locale.or_source(),
                    ..stored
                };
            }
            Ok(None) => without_settings = true,
            Err(error) => {
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "stored settings could not be loaded; using defaults"
                );
                self.push_alert(Modal::alert("common.error.settings_load"));
            }
        }
        self.load_saved_games();
        if without_settings {
            if self.has_played_before() {
                self.settings = Settings::for_upgrade(&self.view.caps);
            }
            self.persist_settings();
        }
    }

    fn load_saved_games(&mut self) {
        let result = self.services.storage.borrow().saved_games();
        match result {
            Ok(entries) => self.ingest_saved_entries(entries),
            Err(error) => self.handle_saved_games_error(error),
        }
    }

    fn ingest_saved_entries(&mut self, entries: Vec<StoredGame>) {
        let mut valid = Vec::with_capacity(entries.len());
        let mut to_clear: Vec<(Option<Variant>, GameId)> = Vec::new();
        let mut alerted = false;
        for (index, entry) in entries.into_iter().enumerate() {
            match entry.game {
                Ok(game) => valid.push(game),
                Err(error) => {
                    tracing::warn!(
                        error = &error as &dyn std::error::Error,
                        "saved game could not be loaded"
                    );
                    if !alerted {
                        self.push_alert(Modal::alert(crate::screens::board::RESUME_FAILED));
                        alerted = true;
                    }
                    if matches!(
                        error,
                        StorageError::Corrupt { .. } | StorageError::Incompatible { .. }
                    ) && (entry.variant.is_some() || index == 0)
                    {
                        to_clear.push((entry.variant, entry.id));
                    }
                }
            }
        }
        self.clear_corrupt_entries(to_clear);
        self.saves.replace_all(valid);
    }

    fn clear_corrupt_entries(&mut self, entries: Vec<(Option<Variant>, GameId)>) {
        for (variant, id) in entries {
            let cleared = match variant {
                Some(variant) => self
                    .services
                    .storage
                    .borrow_mut()
                    .clear_saved_game(variant, id),
                None => self.services.storage.borrow_mut().clear_game(),
            };
            if let Err(error) = cleared {
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "the unusable saved game could not be removed"
                );
            }
        }
    }

    fn handle_saved_games_error(&mut self, error: StorageError) {
        tracing::warn!(
            error = &error as &dyn std::error::Error,
            "saved game could not be loaded"
        );
        self.push_alert(Modal::alert(crate::screens::board::RESUME_FAILED));
        if matches!(
            error,
            StorageError::Corrupt { .. } | StorageError::Incompatible { .. }
        ) {
            self.discard_unusable_save(None);
        }
    }

    /// Whether the storage already holds a game: a saved one, one in the history, or the counters
    /// that stay when the history is cleared. What cannot be read counts as played, because the
    /// older settings are the quiet ones.
    fn has_played_before(&self) -> bool {
        if self.saves.has_saved() {
            return true;
        }
        let storage = self.services.storage.borrow();
        let played = storage
            .history()
            .and_then(|games| Ok(!games.is_empty() || storage.counters()? != Counters::default()));
        played.unwrap_or_else(|error| {
            tracing::warn!(
                error = &error as &dyn std::error::Error,
                "the played games could not be read; starting with the settings of an upgrade"
            );
            true
        })
    }
}
