//! The text dialogs: a title, one or more lines and one to four buttons. They share one size,
//! one drawing, one focus ring, one Enter and one Esc; a member added here is a compile error at
//! every place that must know it.

use ratatui::Frame;
use ratatui::crossterm::event::MouseEvent;
use ratatui::layout::Rect;

use super::dialog::{self, Button, Geometry, NO_KEY, Text, YES_KEY};
use super::graphics_check::GraphicsCheck;
use super::no_moves::DeadEnd;
use super::{SearchProgress, no_moves, pause, search};
use crate::action::{Nav, SearchCommand};
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::i18n::t;
use crate::layout::InterfaceSize;
use crate::mouse;
use crate::screens::ViewCtx;
use crate::screens::focus::{step, tab_forward};

/// The buttons of the no-moves dialog that offers Undo.
#[cfg(feature = "dev")]
pub(super) const NO_MOVES_WITH_UNDO: [&str; 4] = ["undo", "restart", "new_game", "menu"];
/// The buttons of the no-moves dialog without Undo.
#[cfg(feature = "dev")]
pub(super) const NO_MOVES_WITHOUT_UNDO: [&str; 3] = ["restart", "new_game", "menu"];
/// The buttons of the no-win dialog that offers Undo.
#[cfg(feature = "dev")]
const NO_WIN_WITH_UNDO: [&str; 4] = ["undo", "restart", "new_game", "menu"];
/// The buttons of the no-win dialog without Undo.
#[cfg(feature = "dev")]
const NO_WIN_WITHOUT_UNDO: [&str; 3] = ["restart", "new_game", "menu"];

/// A dialog made of text and buttons, the only thing `Text::geometry_for` sizes.
#[derive(Debug, Clone, PartialEq)]
pub enum TextDialog {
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
    /// The graphics check: samples in the oXySol card font and the question whether they look
    /// right.
    GraphicsCheck(GraphicsCheck),
    /// A notice with one button; `message` is a localization key.
    Alert { message: &'static str },
    /// The search for a winnable deal: progress, then the choices once the cap is reached.
    Search(SearchProgress),
    /// The no-moves-left dialog; `can_undo` includes the Undo button when undo is allowed and
    /// possible, and `focus` is the index of the focused button.
    NoMoves { can_undo: bool, focus: usize },
    /// The no-win-possible dialog; `can_undo` includes the Undo button when undo is allowed and
    /// possible, and `focus` is the index of the focused button.
    NoWin { can_undo: bool, focus: usize },
}

impl TextDialog {
    /// A notice showing the text of the localization key `message`.
    pub fn alert(message: &'static str) -> Self {
        TextDialog::Alert { message }
    }

    /// The pause dialog, with focus on "Continue".
    pub fn pause(undo_allowed: bool) -> Self {
        TextDialog::Pause {
            undo_allowed,
            restart_focused: false,
        }
    }

    /// The no-moves-left dialog, with focus on its first button.
    pub fn no_moves(can_undo: bool) -> Self {
        TextDialog::NoMoves { can_undo, focus: 0 }
    }

    /// The no-win-possible dialog, with focus on its first button.
    pub fn no_win(can_undo: bool) -> Self {
        TextDialog::NoWin { can_undo, focus: 0 }
    }

    /// A question showing the text of the localization key `prompt`.
    pub fn confirm(prompt: &'static str, on_yes: Effect) -> Self {
        TextDialog::Confirm {
            prompt,
            on_yes: Box::new(on_yes),
            on_no: None,
            yes_focused: false,
        }
    }

    /// A question whose "No" and Esc do something: `on_no` is applied instead of only closing.
    pub fn confirm_or(prompt: &'static str, on_yes: Effect, on_no: Effect) -> Self {
        TextDialog::Confirm {
            prompt,
            on_yes: Box::new(on_yes),
            on_no: Some(Box::new(on_no)),
            yes_focused: false,
        }
    }

    fn text_with(&self, unicode: bool, reduced_motion: bool) -> Text {
        match self {
            TextDialog::Pause {
                restart_focused, ..
            } => pause::text(*restart_focused),
            TextDialog::Confirm {
                prompt,
                yes_focused,
                ..
            } => Text {
                title: t("common.dialog.confirm_title").into_owned(),
                lines: vec![t(prompt).into_owned()],
                buttons: vec![
                    Button {
                        label: t(YES_KEY).into_owned(),
                        focused: *yes_focused,
                    },
                    Button {
                        label: t(NO_KEY).into_owned(),
                        focused: !*yes_focused,
                    },
                ],
            },
            TextDialog::GraphicsCheck(check) => check.text(),
            TextDialog::Alert { message } => Text {
                title: t("common.dialog.alert_title").into_owned(),
                lines: vec![t(message).into_owned()],
                buttons: vec![Button {
                    label: t("common.dialog.ok").into_owned(),
                    focused: true,
                }],
            },
            TextDialog::Search(progress) => search::text(progress, unicode, reduced_motion),
            TextDialog::NoMoves { can_undo, focus } => no_moves::text(*can_undo, *focus),
            TextDialog::NoWin { can_undo, focus } => {
                no_moves::text_for(DeadEnd::NoWin, *can_undo, *focus)
            }
        }
    }

    /// The title, the lines and the buttons the dialog shows.
    pub(super) fn text(&self) -> Text {
        self.text_with(true, false)
    }

    /// The box that fits the text and the buttons, centered in `area` at `size`.
    pub fn geometry_for(&self, area: Rect, size: InterfaceSize) -> Geometry {
        self.text().geometry_for(area, size)
    }

    /// Draws the box, the text and the buttons.
    pub fn draw(&self, frame: &mut Frame, area: Rect, size: InterfaceSize, ctx: &ViewCtx<'_>) {
        let text = self.text_with(ctx.glyphs.unicode, ctx.settings.reduced_motion);
        text.draw(frame, &text.geometry_for(area, size), ctx);
    }

    /// Whether the dialog hides the board under it: only the pause dialog does.
    pub fn covers_board(&self) -> bool {
        match self {
            TextDialog::Pause { .. } => true,
            TextDialog::Confirm { .. }
            | TextDialog::GraphicsCheck(_)
            | TextDialog::Alert { .. }
            | TextDialog::Search(_)
            | TextDialog::NoMoves { .. }
            | TextDialog::NoWin { .. } => false,
        }
    }

    /// Moves the focus to the next or the previous button, wrapping. A dialog with one button has
    /// no focus to move and reports `false`.
    fn step_focus(&mut self, forward: bool) -> bool {
        match self {
            TextDialog::Pause {
                restart_focused, ..
            } => {
                *restart_focused = !*restart_focused;
                true
            }
            TextDialog::Confirm { yes_focused, .. } => {
                *yes_focused = !*yes_focused;
                true
            }
            TextDialog::GraphicsCheck(check) => {
                check.yes_focused = !check.yes_focused;
                true
            }
            TextDialog::Search(progress) => {
                progress.step_focus(forward);
                true
            }
            TextDialog::NoMoves { can_undo, focus } | TextDialog::NoWin { can_undo, focus } => {
                *focus = step(*focus, no_moves::button_count(*can_undo), forward);
                true
            }
            TextDialog::Alert { .. } => false,
        }
    }

    /// The index of the focused button in the order it is drawn, 0 for a dialog with one button.
    pub fn focus_index(&self) -> usize {
        match self {
            TextDialog::Pause {
                restart_focused, ..
            } => usize::from(*restart_focused),
            TextDialog::Confirm { yes_focused, .. } => usize::from(!*yes_focused),
            TextDialog::GraphicsCheck(check) => usize::from(!check.yes_focused),
            TextDialog::Search(progress) => progress.focus,
            TextDialog::NoMoves { focus, .. } | TextDialog::NoWin { focus, .. } => *focus,
            TextDialog::Alert { .. } => 0,
        }
    }

    /// What pressing button `index` does. Every button closes the dialog.
    fn press(&self, index: usize) -> Effect {
        match self {
            TextDialog::Pause { undo_allowed, .. } if index == pause::RESTART => {
                let prompt = if *undo_allowed {
                    "board.confirm.restart"
                } else {
                    "board.confirm.restart_no_undo"
                };
                Effect::Open(DialogRequest::confirm(prompt, Effect::Restart))
            }
            TextDialog::Pause { .. } => Effect::None,
            TextDialog::Confirm { on_yes, .. } if index == 0 => (**on_yes).clone(),
            TextDialog::Confirm {
                on_no: Some(on_no), ..
            } => (**on_no).clone(),
            TextDialog::Confirm { .. } => Effect::None,
            TextDialog::GraphicsCheck(check) => check.press(index),
            TextDialog::Alert { .. } => Effect::None,
            TextDialog::Search(progress) => Effect::SearchStep(search::command_at(progress, index)),
            TextDialog::NoMoves { can_undo, .. } | TextDialog::NoWin { can_undo, .. } => {
                no_moves::effect_at(*can_undo, index)
            }
        }
    }

    /// The effect of the key's action: Tab, Shift+Tab and the arrows move the focus, Enter presses
    /// the focused button, Esc does what Esc means for this dialog. `None` keeps the dialog open.
    pub fn handle(&mut self, action: Option<Nav>) -> Option<Effect> {
        let action = action?;
        let moves_focus = matches!(action, Nav::Left | Nav::Right | Nav::Up | Nav::Down)
            || tab_forward(action).is_some();
        let forward = tab_forward(action).unwrap_or(!matches!(action, Nav::Left | Nav::Up));
        if moves_focus && self.step_focus(forward) {
            return None;
        }
        match action {
            Nav::Back => Some(self.back()),
            Nav::Select => Some(self.press(self.focus_index())),
            Nav::Up
            | Nav::Down
            | Nav::Left
            | Nav::Right
            | Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End => None,
        }
    }

    /// What Esc does: cancel the search, answer "No", or only close the dialog.
    fn back(&self) -> Effect {
        match self {
            TextDialog::Search(_) => Effect::SearchStep(SearchCommand::Cancel),
            TextDialog::Confirm { .. } | TextDialog::GraphicsCheck(_) => self.press(1),
            TextDialog::Pause { .. }
            | TextDialog::Alert { .. }
            | TextDialog::NoMoves { .. }
            | TextDialog::NoWin { .. } => Effect::None,
        }
    }

    pub(super) fn is_pause(&self) -> bool {
        match self {
            TextDialog::Pause { .. } => true,
            TextDialog::Confirm { .. }
            | TextDialog::GraphicsCheck(_)
            | TextDialog::Alert { .. }
            | TextDialog::Search(_)
            | TextDialog::NoMoves { .. }
            | TextDialog::NoWin { .. } => false,
        }
    }

    /// Handles a mouse event: a click on a button presses it, any other event keeps the dialog
    /// open.
    pub fn handle_mouse(
        &mut self,
        area: Rect,
        event: &MouseEvent,
        size: InterfaceSize,
    ) -> Option<Effect> {
        let cell = mouse::left_press(event)?;
        let index = dialog::button_at(&self.geometry_for(area, size), cell)?;
        Some(self.press(index))
    }

    /// Focused element target and optional index inside the dialog.
    #[cfg(feature = "dev")]
    pub fn dev_focus(&self) -> (&'static str, Option<usize>) {
        match self {
            TextDialog::Pause {
                restart_focused, ..
            } => (
                if *restart_focused {
                    "restart"
                } else {
                    "continue"
                },
                None,
            ),
            TextDialog::Confirm { yes_focused, .. } => {
                (if *yes_focused { "yes" } else { "no" }, None)
            }
            TextDialog::GraphicsCheck(check) => {
                (if check.yes_focused { "yes" } else { "no" }, None)
            }
            TextDialog::Alert { .. } => ("ok", None),
            TextDialog::Search(progress) => ("search_button", Some(progress.focus)),
            TextDialog::NoMoves { can_undo, focus } => {
                let names: &[&str] = if *can_undo {
                    &NO_MOVES_WITH_UNDO
                } else {
                    &NO_MOVES_WITHOUT_UNDO
                };
                (names.get(*focus).copied().unwrap_or("menu"), Some(*focus))
            }
            TextDialog::NoWin { can_undo, focus } => {
                let names: &[&str] = if *can_undo {
                    &NO_WIN_WITH_UNDO
                } else {
                    &NO_WIN_WITHOUT_UNDO
                };
                (names.get(*focus).copied().unwrap_or("menu"), Some(*focus))
            }
        }
    }
}
