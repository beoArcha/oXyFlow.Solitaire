//! Changing screens and loading what each screen shows: the menu history, the statistics, the
//! earned achievements and the clipboard announcement of a copied seed.

use super::super::{App, Modal, Screen};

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
            self.open_modal(Modal::alert("common.error.storage"));
            return;
        }
        self.refresh_menu_history();
        if self.screen == Screen::Stats {
            self.refresh_stats();
        }
    }

    /// Hands the menu the game history, the statistics' zone and a fresh seed for the random replay.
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

    /// Copies a seed to the clipboard and announces the result on the statistics screen. A failure
    /// is logged here, once per attempt, and the seed stays visible as text.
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
}
