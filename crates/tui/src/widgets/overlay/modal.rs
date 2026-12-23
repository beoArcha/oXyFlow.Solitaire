//! The modal layer's state: which dialog is open and what confirming it does.

use super::{
    GuideWindow, HelpWindow, MovesWindow, PlayerWindow, QuickOptions, TextDialog, WinDialog,
    WinSummary,
};
use crate::action::Screen;
use crate::screens::Effect;

/// A dialog over the current screen. A centred modal takes all input and stops the clock; a
/// docked help window does so only while it has the focus.
#[derive(Debug, Clone, PartialEq)]
pub enum Modal {
    /// The help window with its Keys, Rules and Command line tabs.
    Help(HelpWindow),
    /// The content of the guide panel as a window, on a screen too narrow for the panel.
    Guide(GuideWindow),
    /// The entries of the possible moves panel as a window, on a screen too narrow for the panel.
    Moves(MovesWindow),
    /// Quick options: sound, music and board aids, applied and saved at once for all games.
    Quick(QuickOptions),
    /// The player: every music and win piece of the library, played in full.
    Player(PlayerWindow),
    /// The win screen.
    Win(WinDialog),
    /// A dialog made of text and buttons.
    Text(TextDialog),
}

impl Modal {
    /// The help window on its Keys tab, at the top.
    pub fn help() -> Self {
        Modal::Help(HelpWindow::default())
    }

    /// The help window on its Keys tab for the given screen scope.
    pub fn help_for(scope: Screen) -> Self {
        Modal::Help(HelpWindow::new().with_scope(scope))
    }

    /// A notice showing the text of the localization key `message`.
    pub fn alert(message: &'static str) -> Self {
        Modal::Text(TextDialog::alert(message))
    }

    /// The pause dialog, with focus on "Continue".
    pub fn pause(undo_allowed: bool) -> Self {
        Modal::Text(TextDialog::pause(undo_allowed))
    }

    /// The win screen of the game in `summary`, with focus on "New game", no personal best yet and
    /// the default celebration.
    pub fn win(summary: WinSummary) -> Self {
        Modal::Win(WinDialog {
            summary,
            ..WinDialog::default()
        })
    }

    /// The no-moves-left dialog, with focus on its first button.
    pub fn no_moves(can_undo: bool) -> Self {
        Modal::Text(TextDialog::no_moves(can_undo))
    }

    /// The no-win-possible dialog, with focus on its first button.
    pub fn no_win(can_undo: bool) -> Self {
        Modal::Text(TextDialog::no_win(can_undo))
    }

    /// A question showing the text of the localization key `prompt`.
    pub fn confirm(prompt: &'static str, on_yes: Effect) -> Self {
        Modal::Text(TextDialog::confirm(prompt, on_yes))
    }

    /// A question whose "No" and Esc do something: `on_no` is applied instead of only closing.
    pub fn confirm_or(prompt: &'static str, on_yes: Effect, on_no: Effect) -> Self {
        Modal::Text(TextDialog::confirm_or(prompt, on_yes, on_no))
    }
}
