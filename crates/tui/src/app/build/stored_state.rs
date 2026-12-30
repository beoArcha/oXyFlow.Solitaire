//! What a start reads from the storage: the settings and the saved game.

use oxysol_core::achievements::Counters;

use crate::app::{App, Modal};
use crate::settings::Settings;
use crate::storage::StorageError;

impl App {
    /// Loads the settings and the saved game. A start without stored settings stores the ones it
    /// begins with, so a new player's next start is not taken for an upgrade.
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
        self.load_saved_game();
        if without_settings {
            if self.has_played_before() {
                self.settings = Settings::for_upgrade(&self.view.caps);
            }
            self.persist_settings();
        }
    }

    fn load_saved_game(&mut self) {
        let game_result = self.services.storage.borrow().load_game();
        match game_result {
            Ok(saved) => self.saves.set_saved(saved),
            Err(error) => self.handle_saved_game_error(error),
        }
    }

    fn handle_saved_game_error(&mut self, error: StorageError) {
        tracing::warn!(
            error = &error as &dyn std::error::Error,
            "saved game could not be loaded"
        );
        self.push_alert(Modal::alert("common.error.resume"));
        let unusable = matches!(
            error,
            StorageError::Corrupt { .. } | StorageError::Incompatible { .. }
        );
        if !unusable {
            return;
        }
        let retry = matches!(error, StorageError::Corrupt { .. });
        self.discard_unusable_save(None);
        if retry {
            self.load_next_saved_after_corrupt();
        }
    }

    fn load_next_saved_after_corrupt(&mut self) {
        match self.services.storage.borrow().load_game() {
            Ok(saved) => self.saves.set_saved(saved),
            Err(error) => {
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "another saved game could not be loaded after discarding the damaged one"
                );
            }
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
