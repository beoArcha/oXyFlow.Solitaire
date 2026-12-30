//! Autosave: keeps the stored game, the history and the in-memory copy of the save in step with
//! the board. A write that fails is logged and alerted once per operation until it succeeds
//! again; the game goes on.

use std::time::Duration;

use super::{App, Modal};
use crate::action::Screen;
use crate::events::AppEvent;
use crate::storage::{AssistCounters, GameCounters, GameId, Outcome, SavedGame, StorageError};

const WRITE_FAILED_ALERT: &str = "common.error.storage";

pub(super) fn millis(elapsed: Duration) -> u64 {
    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
}

pub(super) fn move_count(moves: usize) -> u32 {
    u32::try_from(moves).unwrap_or(u32::MAX)
}

/// The game that could not be restored: its id, playing time and move count.
pub(super) type Unusable = (GameId, u64, u32);

impl App {
    /// Saves or finishes the game after the board reported a change of the session.
    pub(super) fn sync_board(&mut self) {
        if !self.screens.board.take_dirty() {
            return;
        }
        if self.screens.board.is_won() {
            if let Some(session) = self.screens.board.session() {
                self.emit(AppEvent::GameWon {
                    variant: session.variant(),
                    restarted: self.game_restarted,
                    without_help: self.screens.board.without_help(),
                });
            }
            self.finish_won();
        } else {
            self.save_board();
        }
    }

    /// Writes the running game with the playing time so far. Does nothing without a recorded
    /// game or for a solved one.
    pub(super) fn save_board(&mut self) {
        let (Some(id), Some(session)) =
            (self.screens.board.game_id(), self.screens.board.session())
        else {
            return;
        };
        if self.screens.board.is_won() {
            return;
        }
        let game = SavedGame {
            id,
            record: session.record(),
            elapsed_ms: millis(self.screens.board.elapsed(self.now)),
            undo_allowed: self.screens.board.undo_allowed(),
        };
        let result = self.services.storage.borrow_mut().save_game(&game);
        self.saved = Some(game);
        self.note_write(result, "the game could not be saved");
        self.write_assist(id);
    }

    /// Stores the assist counters of the running game when they differ from what is stored, so
    /// that a move which counts nothing and a resume do not write.
    fn write_assist(&mut self, id: GameId) {
        let now = self.screens.board.assist();
        let known = self
            .assist_written
            .filter(|(written, _)| *written == id)
            .map_or_else(AssistCounters::default, |(_, counters)| counters);
        if now == known {
            return;
        }
        let result = self.services.storage.borrow_mut().record_assist(id, now);
        if result.is_ok() {
            self.assist_written = Some((id, now));
        }
        self.note_write(result, "the assist counters could not be recorded");
    }

    fn finish_won(&mut self) {
        let Some(id) = self.screens.board.game_id() else {
            return;
        };
        if self.saved.take().is_none() {
            return;
        }
        let elapsed_ms = millis(self.screens.board.elapsed(self.now));
        let session = self.screens.board.session();
        let variant = session.map(|s| s.variant());
        let moves = session.map_or(0, |s| move_count(s.moves_made()));
        self.write_assist(id);
        let finished =
            self.services
                .storage
                .borrow_mut()
                .finish_game(id, Outcome::Won, elapsed_ms, moves);
        self.note_write(finished, "the won game could not be recorded");
        let cleared = self.services.storage.borrow_mut().clear_game();
        self.note_write(cleared, "the saved game could not be removed");
        tracing::info!(
            id = id.0,
            ?variant,
            outcome = ?Outcome::Won,
            elapsed_ms,
            moves,
            "game finished"
        );
    }

    /// Restarts the running game. In a game without undo the restart is counted and written at
    /// once to its history row, so a quit or a crash cannot lose it. Returns whether a session
    /// was restarted.
    pub(super) fn restart_game(&mut self) -> bool {
        self.drop_best_line();
        self.drop_winnable();
        if self.screens.board.session().is_none() {
            return false;
        }
        if self.screens.board.restart(self.now)
            && let Some(id) = self.screens.board.game_id()
        {
            let result = self.services.storage.borrow_mut().record_restart(id);
            self.note_write(result, "the restart could not be recorded");
        }
        true
    }

    /// The counters of a resumed game, from its history row; zero when there is no such row or
    /// they cannot be read.
    pub(super) fn stored_counters(&self, id: GameId) -> GameCounters {
        match self.services.storage.borrow().game_counters(id) {
            Ok(counters) => counters.unwrap_or_default(),
            Err(error) => {
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "the counters of the saved game could not be read"
                );
                GameCounters::default()
            }
        }
    }

    /// Closes the stored game as abandoned before another one is dealt over it.
    pub(super) fn abandon_saved(&mut self) {
        self.save_board();
        let Some(saved) = self.saved.take() else {
            return;
        };
        let moves = move_count(saved.record.cursor);
        let finished = self.services.storage.borrow_mut().finish_game(
            saved.id,
            Outcome::Abandoned,
            saved.elapsed_ms,
            moves,
        );
        self.note_write(finished, "the abandoned game could not be recorded");
        let cleared = self.services.storage.borrow_mut().clear_game();
        self.note_write(cleared, "the saved game could not be removed");
        tracing::info!(
            id = saved.id.0,
            variant = ?saved.record.variant,
            outcome = ?Outcome::Abandoned,
            elapsed_ms = saved.elapsed_ms,
            moves,
            "game finished"
        );
    }

    /// Drops a save that cannot be used. The caller alerts the player; a failure here is only
    /// logged, once, because there is nothing left to protect.
    pub(super) fn discard_unusable_save(&mut self, game: Option<Unusable>) {
        self.saved = None;
        let finished = match game {
            Some((id, elapsed_ms, moves)) => self.services.storage.borrow_mut().finish_game(
                id,
                Outcome::Abandoned,
                elapsed_ms,
                moves,
            ),
            None => Ok(()),
        };
        let cleared = self.services.storage.borrow_mut().clear_game();
        let result = finished.and(cleared);
        if let Err(error) = result {
            tracing::warn!(
                error = &error as &dyn std::error::Error,
                "the unusable saved game could not be removed"
            );
        }
    }

    /// Reports a failed write once per operation until that write succeeds again: one log
    /// record and one alert.
    pub(super) fn note_write(&mut self, result: Result<(), StorageError>, what: &'static str) {
        match result {
            Ok(()) => self.writes_failed.retain(|operation| *operation != what),
            Err(error) => {
                if self.writes_failed.contains(&what) {
                    return;
                }
                self.writes_failed.push(what);
                tracing::warn!(error = &error as &dyn std::error::Error, "{what}");
                self.push_alert(Modal::alert(WRITE_FAILED_ALERT));
            }
        }
    }

    /// Shows the board; a modal that takes the keys keeps the clock stopped.
    pub(super) fn enter_board(&mut self) {
        self.goto(Screen::Board);
        self.show_full_screen_hint();
    }
}
