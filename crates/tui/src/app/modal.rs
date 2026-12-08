//! The modal layer's state: which dialog is open and what confirming it does.

use super::Screen;
use super::search::SearchProgress;
use crate::celebration::CelebrationId;
use crate::screens::Effect;
use crate::settings::WasteKey;
use crate::widgets::overlay::{
    CommandLine, GraphicsCheck, GuideWindow, HelpKeys, HowToPlay, MovesWindow, PersonalBest,
    QuickOptions, WinState,
};

/// A dialog over the current screen. While one is open it takes all input and the clock stops.
#[derive(Debug, Clone, PartialEq)]
pub enum Modal {
    /// The keys of the help window, with the scroll of its Keys tab.
    Help(HelpKeys),
    /// The rules of one game, with tabs for the others.
    HowToPlay(HowToPlay),
    /// The options of `oxysol --help`, the third tab of the help window.
    CommandLine(CommandLine),
    /// The content of the guide panel as a window, on a screen too narrow for the panel.
    Guide(GuideWindow),
    /// The entries of the possible moves panel as a window, on a screen too narrow for the panel.
    Moves(MovesWindow),
    /// Quick options: sound, music and board aids, applied and saved at once for all games.
    Quick(QuickOptions),
    /// The pause dialog; `restart_focused` is true when the Restart button has focus.
    Pause {
        undo_allowed: bool,
        restart_focused: bool,
    },
    /// A question; `on_yes` is applied only when the player confirms. "No" and Esc apply `on_no`,
    /// or only close the dialog without one. Focus starts on "No".
    Confirm {
        prompt: &'static str,
        on_yes: Box<Effect>,
        on_no: Option<Box<Effect>>,
        yes_focused: bool,
    },
    /// The graphics check: samples in the oXySol card font and the question whether they look right.
    GraphicsCheck(GraphicsCheck),
    /// A notice with one button; `message` is a localization key.
    Alert { message: &'static str },
    /// The search for a winnable deal: progress, then the choices once the cap is reached.
    Search(SearchProgress),
    /// The win screen; `focus` is the index of the focused control, `best` the personal bests
    /// the game set, `celebration` the chosen celebration id, and `win` the animation and sound
    /// state (filled in when the dialog opens).
    Win {
        focus: usize,
        best: PersonalBest,
        celebration: CelebrationId,
        win: WinState,
    },
    /// The no-moves-left dialog; `can_undo` includes the Undo button when undo is allowed and
    /// possible, and `focus` is the index of the focused button.
    NoMoves { can_undo: bool, focus: usize },
}

impl Modal {
    /// The help window on its Keys tab, at the top.
    pub fn help() -> Self {
        Modal::Help(HelpKeys::default())
    }

    /// The help window on its Keys tab for the given screen scope.
    pub fn help_for(scope: Screen) -> Self {
        Modal::Help(HelpKeys::default().with_scope(scope))
    }

    /// A notice showing the text of the localization key `message`.
    pub fn alert(message: &'static str) -> Self {
        Modal::Alert { message }
    }

    /// The pause dialog, with focus on "Continue".
    pub fn pause(undo_allowed: bool) -> Self {
        Modal::Pause {
            undo_allowed,
            restart_focused: false,
        }
    }

    /// The win screen, with focus on "New game", no personal best yet and the default celebration.
    pub fn win() -> Self {
        Modal::Win {
            focus: 0,
            best: PersonalBest::default(),
            celebration: CelebrationId::default(),
            win: WinState::default(),
        }
    }

    /// The no-moves-left dialog, with focus on its first button.
    pub fn no_moves(can_undo: bool) -> Self {
        Modal::NoMoves { can_undo, focus: 0 }
    }

    /// A question showing the text of the localization key `prompt`.
    pub fn confirm(prompt: &'static str, on_yes: Effect) -> Self {
        Modal::Confirm {
            prompt,
            on_yes: Box::new(on_yes),
            on_no: None,
            yes_focused: false,
        }
    }

    /// A question whose "No" and Esc do something: `on_no` is applied instead of only closing.
    pub fn confirm_or(prompt: &'static str, on_yes: Effect, on_no: Effect) -> Self {
        Modal::Confirm {
            prompt,
            on_yes: Box::new(on_yes),
            on_no: Some(Box::new(on_no)),
            yes_focused: false,
        }
    }

    /// The effective waste-key mode stored by Help or How to play, if this modal carries one.
    pub const fn waste_key(&self) -> Option<WasteKey> {
        match self {
            Modal::Help(state) => Some(state.waste_key),
            Modal::HowToPlay(state) => Some(state.waste_key),
            Modal::CommandLine(_)
            | Modal::Guide(_)
            | Modal::Moves(_)
            | Modal::Quick(_)
            | Modal::Pause { .. }
            | Modal::Confirm { .. }
            | Modal::GraphicsCheck(_)
            | Modal::Alert { .. }
            | Modal::Search(_)
            | Modal::Win { .. }
            | Modal::NoMoves { .. } => None,
        }
    }

    /// Sets the screen scope shown by the Keys tab of Help.
    pub fn set_scope(&mut self, scope: Screen) {
        match self {
            Modal::Help(state) => state.scope = scope,
            Modal::HowToPlay(_)
            | Modal::CommandLine(_)
            | Modal::Guide(_)
            | Modal::Moves(_)
            | Modal::Quick(_)
            | Modal::Pause { .. }
            | Modal::Confirm { .. }
            | Modal::GraphicsCheck(_)
            | Modal::Alert { .. }
            | Modal::Search(_)
            | Modal::Win { .. }
            | Modal::NoMoves { .. } => {}
        }
    }

    /// Sets the effective waste-key mode on Help or How to play modals.
    pub fn set_waste_key(&mut self, waste_key: WasteKey) {
        match self {
            Modal::Help(state) => state.waste_key = waste_key,
            Modal::HowToPlay(state) => state.waste_key = waste_key,
            Modal::CommandLine(_)
            | Modal::Guide(_)
            | Modal::Moves(_)
            | Modal::Quick(_)
            | Modal::Pause { .. }
            | Modal::Confirm { .. }
            | Modal::GraphicsCheck(_)
            | Modal::Alert { .. }
            | Modal::Search(_)
            | Modal::Win { .. }
            | Modal::NoMoves { .. } => {}
        }
    }
}
