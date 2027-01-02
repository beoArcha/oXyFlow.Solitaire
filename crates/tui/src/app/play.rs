//! A move played by its snapshot code: the shell refuses what stands in the way, then the
//! board plays the move along the path of a move of the hand.

use thiserror::Error;

use super::{App, Modal};
use crate::action::Screen;
use crate::clock::Instant;
use crate::effect::Effect;
use crate::screens::board::PlayError;
use crate::widgets::overlay::TextDialog;
use crate::widgets::too_small::{MIN_HEIGHT, MIN_WIDTH};

/// Why the shell did not play a move code. Every variant leaves the screen, the game, its history
/// and its counters as they were, saves nothing and plays no sound.
#[derive(Debug, Error)]
pub enum PlayRefusal {
    #[error(
        "the terminal is smaller than the game's minimum of {MIN_WIDTH}x{MIN_HEIGHT}; nothing can be played on it"
    )]
    TooSmall,
    #[error("play works only on the board; {screen} is shown now")]
    NotOnBoard { screen: &'static str },
    #[error("the quit question is open; answer it first")]
    QuitAsked,
    #[error("the game is paused; close the pause dialog first")]
    Paused,
    #[error("the {dialog} is open; it has to be closed first")]
    Dialog { dialog: &'static str },
    #[error(transparent)]
    Board(#[from] PlayError),
}

/// The screen as the refusals name it.
pub(super) const fn screen_name(screen: Screen) -> &'static str {
    match screen {
        Screen::MainMenu => "the main menu",
        Screen::GameSelect => "the game picker",
        Screen::Board => "the board",
        Screen::Settings => "the settings screen",
        Screen::Stats => "the statistics screen",
        Screen::Achievements => "the achievements screen",
    }
}

/// What an open dialog means for a played move: the pause dialog stops the game, and any other one
/// holds the keys. Exhaustive over [`Modal`] and [`TextDialog`], so a new dialog names itself here.
pub(super) fn dialog_refusal(modal: &Modal) -> PlayRefusal {
    match modal {
        Modal::Help(_) => PlayRefusal::Dialog {
            dialog: "help window",
        },
        Modal::Guide(_) => PlayRefusal::Dialog {
            dialog: "guide window",
        },
        Modal::Moves(_) => PlayRefusal::Dialog {
            dialog: "possible moves window",
        },
        Modal::Quick(_) => PlayRefusal::Dialog {
            dialog: "quick options window",
        },
        Modal::Player(_) => PlayRefusal::Dialog {
            dialog: "player window",
        },
        Modal::Win(_) => PlayRefusal::Dialog {
            dialog: "win screen",
        },
        Modal::Text(dialog) => match dialog {
            TextDialog::Pause { .. } => PlayRefusal::Paused,
            TextDialog::Confirm { .. } => PlayRefusal::Dialog {
                dialog: "confirmation",
            },
            TextDialog::GraphicsCheck(_) => PlayRefusal::Dialog {
                dialog: "graphics check",
            },
            TextDialog::Alert { .. } => PlayRefusal::Dialog { dialog: "notice" },
            TextDialog::Search(_) => PlayRefusal::Dialog {
                dialog: "search dialog",
            },
            TextDialog::NoMoves { .. } => PlayRefusal::Dialog {
                dialog: "no-moves dialog",
            },
            TextDialog::NoWin { .. } => PlayRefusal::Dialog {
                dialog: "no-win dialog",
            },
        },
    }
}

impl App {
    /// Plays the move `code` of the running game as the player's own move: the same save, win
    /// handling, sound cues, counters and events a move of the hand gets. A refusal changes
    /// nothing and steps no frame.
    pub fn play_code(&mut self, code: &str, now: Instant) -> Result<(), PlayRefusal> {
        self.refuse_play()?;
        let effect = self.screens.board.play_code(code)?;
        self.now = now;
        self.view.clear_pointer();
        self.events.advance(now);
        if !matches!(effect, Effect::None) {
            self.apply(effect);
        }
        self.after_input();
        Ok(())
    }

    /// What stands between the player and a move by its code: the size notice, another screen, the
    /// quit question, a won game, and a dialog that holds the keys. A docked window without the
    /// focus does not hold them, and the board below takes the move.
    fn refuse_play(&self) -> Result<(), PlayRefusal> {
        if self.too_small() {
            return Err(PlayRefusal::TooSmall);
        }
        if self.screen != Screen::Board {
            return Err(PlayRefusal::NotOnBoard {
                screen: screen_name(self.screen),
            });
        }
        if self.overlays.quit_asked.is_some() {
            return Err(PlayRefusal::QuitAsked);
        }
        if self.screens.board.is_won() {
            return Err(PlayError::Won.into());
        }
        if self.modal_takes_keys() {
            return match self.overlays.modal.as_ref() {
                Some(modal) => Err(dialog_refusal(modal)),
                None => Ok(()),
            };
        }
        Ok(())
    }
}
