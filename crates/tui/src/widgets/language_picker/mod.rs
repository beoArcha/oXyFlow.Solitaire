//! The language selector of the main menu in the top-left corner. At rest it shows `[flag] PL ▼`
//! (`PL v` in ASCII or 16-color mode, where the code replaces the flag); while it has the focus it
//! adds the side arrows `◄ [flag] PL ► ▼` (`< PL > v`). Left and Right, or a click on an arrow,
//! switch to the neighbouring language at once; `▼`, Down and Enter open a list of the offered
//! (completely translated) languages, in which the codes are dimmed, chosen by arrows and Enter or
//! by a click, closed by Esc or a click outside. A tooltip names the language in itself while the
//! pointer is over the selector or it has the focus.
//!
//! The picker only reports the language the player chose; the caller applies and saves it as the
//! same setting as the Language row of the settings screen.

mod draw;

use ratatui::crossterm::event::{MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use crate::action::Action;
use crate::i18n::Locale;
use crate::mouse::{contains, left_press, wheel_action};
use crate::screens::focus::step;

/// What the picker made of a mouse event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pointed {
    /// Not the picker's: the event goes on to the rest of the screen.
    Ignored,
    /// The picker used the event; nothing else should react to it.
    Handled,
    /// The selector was clicked and takes the keyboard focus.
    Focus,
    /// The player chose this language.
    Choose(Locale),
}

#[derive(Debug, Default, Clone)]
struct Spots {
    body: Rect,
    left: Rect,
    right: Rect,
    down: Rect,
    list: Rect,
    entries: Vec<Rect>,
}

/// State of the selector: whether its list is open and where it was drawn last.
#[derive(Debug, Default)]
pub struct LanguagePicker {
    open: Option<usize>,
    pointer: Option<(u16, u16)>,
    spots: Spots,
}

fn index_of(locale: Locale) -> usize {
    Locale::offered()
        .iter()
        .position(|candidate| *candidate == locale)
        .unwrap_or(0)
}

fn shifted(current: Locale, forward: bool) -> Locale {
    let languages = Locale::offered();
    let next = step(index_of(current), languages.len(), forward);
    languages.get(next).copied().unwrap_or(current)
}

impl LanguagePicker {
    /// A closed selector.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the list of languages is open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Closes the list without choosing.
    pub fn close(&mut self) {
        self.open = None;
    }

    /// Forgets the pointer over the selector, so that its tooltip waits for the next hover.
    pub fn forget_hover(&mut self) {
        self.pointer = None;
    }

    pub(crate) fn focus_index(&self) -> usize {
        self.open.unwrap_or(0)
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_tooltip_visible(&self, focused: bool) -> bool {
        self.open.is_none()
            && (focused
                || self
                    .pointer
                    .is_some_and(|cell| contains(self.spots.body, cell)))
    }

    fn open_at(&mut self, current: Locale) {
        self.open = Some(index_of(current));
    }

    /// Handles a key while the selector has the focus or its list is open. Returns the language
    /// the player chose, if any. While the list is open it takes every key.
    pub fn on_action(&mut self, action: Action, current: Locale) -> Option<Locale> {
        if let Some(index) = self.open {
            return self.on_open_action(index, action);
        }
        match action {
            Action::Left => Some(shifted(current, false)),
            Action::Right => Some(shifted(current, true)),
            Action::Down | Action::Select => {
                self.open_at(current);
                None
            }
            Action::Up
            | Action::FocusNext
            | Action::FocusPrevious
            | Action::Back
            | Action::PageUp
            | Action::PageDown
            | Action::Home
            | Action::End
            | Action::Quit
            | Action::ForceQuit
            | Action::Help
            | Action::Rules
            | Action::Dock
            | Action::DockFocus
            | Action::Guide
            | Action::Moves
            | Action::Options
            | Action::Stock
            | Action::QuickMove
            | Action::WasteQuickMove
            | Action::RunMore
            | Action::RunLess
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomAuto
            | Action::Undo
            | Action::Redo
            | Action::Hint
            | Action::Winnable
            | Action::Finish
            | Action::Restart
            | Action::NewGame
            | Action::Pause
            | Action::Menu
            | Action::CopySeed
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen
            | Action::CheckWinnable
            | Action::CheckAllWinnable => None,
        }
    }

    fn on_open_action(&mut self, index: usize, action: Action) -> Option<Locale> {
        let languages = Locale::offered();
        let len = languages.len();
        match action {
            Action::Up => self.open = Some(step(index, len, false)),
            Action::Down => self.open = Some(step(index, len, true)),
            Action::Select => {
                self.open = None;
                return languages.get(index).copied();
            }
            Action::Back => self.open = None,
            Action::Left
            | Action::Right
            | Action::FocusNext
            | Action::FocusPrevious
            | Action::PageUp
            | Action::PageDown
            | Action::Home
            | Action::End
            | Action::Quit
            | Action::ForceQuit
            | Action::Help
            | Action::Rules
            | Action::Dock
            | Action::DockFocus
            | Action::Guide
            | Action::Moves
            | Action::Options
            | Action::Stock
            | Action::QuickMove
            | Action::WasteQuickMove
            | Action::RunMore
            | Action::RunLess
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomAuto
            | Action::Undo
            | Action::Redo
            | Action::Hint
            | Action::Winnable
            | Action::Finish
            | Action::Restart
            | Action::NewGame
            | Action::Pause
            | Action::Menu
            | Action::CopySeed
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen
            | Action::CheckWinnable
            | Action::CheckAllWinnable => {}
        }
        None
    }

    /// Handles a mouse event. While the list is open it takes every event.
    pub fn on_mouse(&mut self, event: &MouseEvent, current: Locale) -> Pointed {
        self.pointer = Some((event.column, event.row));
        if let Some(index) = self.open {
            return self.on_open_mouse(index, event);
        }
        let Some(cell) = left_press(event) else {
            return Pointed::Ignored;
        };
        let spots = &self.spots;
        if contains(spots.left, cell) {
            Pointed::Choose(shifted(current, false))
        } else if contains(spots.right, cell) {
            Pointed::Choose(shifted(current, true))
        } else if contains(spots.down, cell) {
            self.open_at(current);
            Pointed::Focus
        } else if contains(spots.body, cell) {
            Pointed::Focus
        } else {
            Pointed::Ignored
        }
    }

    fn on_open_mouse(&mut self, index: usize, event: &MouseEvent) -> Pointed {
        if let Some(action) = wheel_action(event) {
            self.on_open_action(index, action);
            return Pointed::Handled;
        }
        let cell = (event.column, event.row);
        let over = self
            .spots
            .entries
            .iter()
            .position(|entry| contains(*entry, cell));
        if event.kind == MouseEventKind::Moved {
            self.open = over.or(self.open);
        } else if left_press(event).is_some() {
            return self.on_open_press(over, cell);
        }
        Pointed::Handled
    }

    fn on_open_press(&mut self, over: Option<usize>, cell: (u16, u16)) -> Pointed {
        match over.and_then(|index| Locale::offered().get(index).copied()) {
            Some(locale) => {
                self.open = None;
                Pointed::Choose(locale)
            }
            None => {
                if !contains(self.spots.list, cell) {
                    self.open = None;
                }
                Pointed::Handled
            }
        }
    }
}

#[cfg(test)]
mod tests;
