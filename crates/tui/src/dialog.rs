//! Requests from a screen or dialog to open a modal window.
//!
//! Screens and dialogs describe which dialog they want open with pure data; the application
//! turns each request into a modal and fills in its widget state.

/// Localization key of the question asked before quitting.
pub(crate) const QUIT_PROMPT: &str = "board.confirm.quit";

/// A request to open a modal dialog, carrying only the data the application cannot derive on its
/// own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogRequest<E> {
    /// The help window on its Keys tab for the active screen.
    Help,
    /// The board guide as a window, on a screen too narrow for the side panel.
    Guide,
    /// The possible moves list as a window, on a screen too narrow for the side panel.
    Moves,
    /// Quick options for sound, music and board aids.
    QuickOptions,
    /// The sound player window listing every music and win piece.
    Player,
    /// The win dialog for the solved game.
    Win,
    /// The pause dialog; `undo_allowed` picks the restart confirmation wording.
    Pause { undo_allowed: bool },
    /// A yes/no question; `prompt` is a localization key and `on_yes` runs on confirmation.
    Confirm {
        prompt: &'static str,
        on_yes: Box<E>,
    },
    /// A one-button notice; `message` is a localization key.
    Alert { message: &'static str },
    /// The no-moves-left dialog; `can_undo` offers the Undo button.
    NoMoves { can_undo: bool },
    /// The no-win-possible dialog; `can_undo` offers the Undo button.
    NoWin { can_undo: bool },
}

impl<E> DialogRequest<E> {
    /// A yes/no question showing the text of the localization key `prompt`.
    pub fn confirm(prompt: &'static str, on_yes: E) -> Self {
        Self::Confirm {
            prompt,
            on_yes: Box::new(on_yes),
        }
    }

    /// A notice showing the text of the localization key `message`.
    pub const fn alert(message: &'static str) -> Self {
        Self::Alert { message }
    }
}
