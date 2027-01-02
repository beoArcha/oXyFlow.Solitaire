//! Opening a win celebration screen by id for developer inspection without winning the game.

use thiserror::Error;

use super::App;
use super::play::{DialogRefusal, dialog_refusal, screen_name};
use crate::action::Screen;
use crate::celebration::CelebrationId;
use crate::clock::Instant;
use crate::widgets::too_small::{MIN_HEIGHT, MIN_WIDTH};

/// Why the shell did not open a requested win celebration preview. Every variant leaves the
/// screen, the game, its counters, saves, picker and frame as they were.
#[derive(Debug, Error)]
pub enum WinRefusal {
    #[error(
        "the terminal is smaller than the game's minimum of {MIN_WIDTH}x{MIN_HEIGHT}; no win can be shown on it"
    )]
    TooSmall,
    #[error("no game is running")]
    NoGame,
    #[error("win works only on the board; {screen} is shown now")]
    NotOnBoard { screen: &'static str },
    #[error("the quit question is open; answer it first")]
    QuitAsked,
    #[error("the game is paused; close the pause dialog first")]
    Paused,
    #[error("the {dialog} is open; it has to be closed first")]
    Dialog { dialog: &'static str },
}

impl From<DialogRefusal> for WinRefusal {
    fn from(refusal: DialogRefusal) -> Self {
        match refusal {
            DialogRefusal::Paused => Self::Paused,
            DialogRefusal::Open(dialog) => Self::Dialog { dialog },
        }
    }
}

impl App {
    /// Opens the real win screen for `id` over the running game without changing victory state,
    /// statistics, history, achievements, saves, export or the celebration picker.
    pub fn show_win(&mut self, id: CelebrationId, now: Instant) -> Result<(), WinRefusal> {
        self.refuse_win()?;
        self.now = now;
        self.view.clear_pointer();
        self.events.advance(now);
        self.open_win_celebration(id);
        self.after_input();
        Ok(())
    }

    fn refuse_win(&self) -> Result<(), WinRefusal> {
        if self.too_small() {
            return Err(WinRefusal::TooSmall);
        }
        if self.screen != Screen::Board {
            return Err(WinRefusal::NotOnBoard {
                screen: screen_name(self.screen),
            });
        }
        if self.screens.board.session().is_none() {
            return Err(WinRefusal::NoGame);
        }
        if self.overlays.quit_asked.is_some() {
            return Err(WinRefusal::QuitAsked);
        }
        if let Some(modal) = self.overlays.modal.as_ref() {
            return Err(dialog_refusal(modal).into());
        }
        Ok(())
    }
}
