//! Changing screens and loading what each screen shows: the menu history, the statistics, the
//! earned achievements, the clipboard announcement of a copied seed and the export of a game.

use super::super::{App, Modal};
use crate::action::Screen;
use crate::export::ExportRequest;

/// The text of `error` with every source under it, for one log line: `Display` of an
/// [`crate::export::ExportError`] names the step, and the sources name the cause.
fn cause_chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut next = error.source();
    while let Some(error) = next {
        text.push_str(": ");
        text.push_str(&error.to_string());
        next = error.source();
    }
    text
}

impl App {
    pub(in crate::app) fn goto(&mut self, screen: Screen) {
        if self.screen == Screen::Board && screen != Screen::Board {
            self.save_board();
        }
        if self.screen == Screen::Stats && screen != Screen::Stats {
            self.stop_stats_check();
        }
        if screen == Screen::MainMenu {
            self.refresh_menu_history();
        }
        let was_in_game = self.screen == Screen::Board;
        self.screen = screen;
        let in_game = self.screen == Screen::Board;
        if in_game != was_in_game {
            self.audio.set_in_game(in_game);
        }
        if was_in_game && screen == Screen::MainMenu {
            self.screens.menu.focus_resume();
        }
        if screen == Screen::Stats {
            self.refresh_stats();
        }
        if screen == Screen::Achievements {
            self.refresh_achievements();
        }
        if screen == Screen::Board && self.modal.is_none() {
            self.screens.board.resume_clock(self.now);
        } else {
            self.screens.board.pause_clock(self.now);
        }
    }

    fn refresh_stats(&mut self) {
        let result = self.storage.borrow().history();
        match result {
            Ok(records) => self.screens.stats.show(records),
            Err(error) => {
                tracing::warn!(%error, "the game history could not be read");
                self.screens.stats.show_failure();
            }
        }
    }

    fn refresh_achievements(&mut self) {
        let result = self.storage.borrow().earned_achievements();
        match result {
            Ok(earned) => self.screens.achievements.show(earned),
            Err(error) => {
                tracing::warn!(%error, "earned achievements could not be read");
                self.screens.achievements.show_failure();
            }
        }
    }

    pub(super) fn clear_history(&mut self) {
        let result = self.storage.borrow_mut().clear_history();
        if let Err(error) = result {
            tracing::warn!(%error, "the game history could not be cleared");
            self.push_alert(Modal::alert("common.error.clear_history"));
            return;
        }
        self.refresh_menu_history();
        if self.screen == Screen::Stats {
            self.refresh_stats();
        }
    }

    /// Hands the menu the game history, the statistics' zone and a fresh seed for random replay.
    /// A fresh seed is drawn only while there is a game to replay, so the seeds of new games do not
    /// move on an empty history.
    pub(in crate::app) fn refresh_menu_history(&mut self) {
        let history = self.storage.borrow().history();
        if let Err(error) = &history {
            tracing::warn!(%error, "the game history could not be read");
        }
        let fresh_seed = match &history {
            Ok(games) if !games.is_empty() => (self.seeds)(),
            Ok(_) | Err(_) => 0,
        };
        self.screens
            .menu
            .set_history(history, self.zone, fresh_seed);
    }

    /// Copies a seed to the clipboard and announces the result on the statistics and board
    /// screens. A failure is logged here, once per attempt, and the seed stays visible as text.
    pub(super) fn copy_seed(&mut self, seed: u64) {
        let copied = match self.clipboard.copy(&seed.to_string()) {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(%error, "the seed could not be copied");
                false
            }
        };
        self.screens.stats.announce_copy(seed, copied);
        self.screens.board.announce_copy(seed, copied);
    }

    /// Writes the export of the running game and announces the file name, or that it failed.
    /// The cause of a failure is logged here, once per attempt, and the game goes on.
    pub(super) fn export_game(&mut self) {
        let Some(session) = self.screens.board.session() else {
            return;
        };
        let elapsed_seconds = self.screens.board.elapsed(self.now).as_secs();
        let request = ExportRequest {
            session,
            view: self.settings.export_view,
            format: self.settings.export_format,
            elapsed_seconds,
        };
        let outcome = match self.exporter.export(request) {
            Ok(name) => Some(name),
            Err(error) => {
                tracing::warn!(
                    error = %cause_chain(&error),
                    "the game could not be exported"
                );
                None
            }
        };
        self.screens.board.announce_export(outcome);
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::export::ExportError;

    #[derive(Debug, thiserror::Error)]
    #[error("the export of `{game}` is not valid JSON")]
    struct Invalid {
        game: String,
    }

    #[test]
    fn one_log_line_names_the_step_and_every_cause_under_it() {
        let inner = Invalid {
            game: "klondike_one".to_owned(),
        };
        let error = ExportError::Io(std::io::Error::other(inner));
        let chain = cause_chain(&error);
        assert_eq!(
            chain,
            "the export could not be written: the export of `klondike_one` is not valid JSON"
        );
        assert!(chain.contains("klondike_one"));
        assert!(error.source().is_some(), "the io error keeps its source");
    }
}
