//! The language selector of the main menu in the top-left corner. At rest it shows `[flag] PL ▼`
//! (`PL ▼` in 16-color mode and `PL v` in ASCII, where the code replaces the flag); while it has
//! the focus it adds the side arrows `◄ [flag] PL ► ▼` (`◄ PL ► ▼`, `< PL > v`). The corner flag
//! sits in a one-cell frame of the text style, while a flag in the open list sits between two
//! cells of a mid-tone ground, so its white and black stripes show on any ground. While the list
//! is open the selector shows the framed flag or code with no arrows. Left and Right,
//! or a click on an arrow, switch to the neighbouring language at once; Enter, Space and a click on
//! `▼` open a list of the offered (completely translated) languages, in which the codes are dimmed,
//! chosen by arrows and Enter or by a click, closed by Esc or a click outside; a list too long for the
//! screen has the scroll bar of the other lists. A tooltip names the
//! language in itself while the pointer is over the selector or it has the focus.
//!
//! The picker only reports the language the player chose; the caller applies and saves it as the
//! same setting as the Language row of the settings screen.

mod draw;
#[cfg(feature = "dev")]
mod targets;

use ratatui::crossterm::event::{MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use crate::action::Nav;
use crate::i18n::Locale;
use crate::mouse::{contains, left_press, wheel_action};
use crate::widgets::focus::step;
use crate::widgets::scrollbar::{self, Metrics};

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
    list_offset: usize,
    track: Rect,
}

/// State of the selector: whether its list is open and where it was drawn last.
#[derive(Debug, Default)]
pub struct LanguagePicker {
    open: Option<usize>,
    pointer: Option<(u16, u16)>,
    spots: Spots,
    offset: usize,
    drag: Option<u16>,
}

fn index_of(locale: Locale) -> usize {
    Locale::offered()
        .iter()
        .position(|candidate| *candidate == locale)
        .unwrap_or(0)
}

fn sticky_window(previous: usize, len: usize, highlighted: usize, capacity: usize) -> usize {
    let shown = capacity.max(1).min(len);
    let max_start = len.saturating_sub(shown);
    let mut start = previous.min(max_start);
    if highlighted < start {
        start = highlighted;
    } else if shown > 0 && highlighted >= start + shown {
        start = highlighted + 1 - shown;
    }
    start.min(max_start)
}

fn shifted(current: Locale, forward: bool) -> Locale {
    let languages = Locale::offered();
    let next = step(index_of(current), languages.len(), forward);
    languages.get(next).copied().unwrap_or(current)
}

impl LanguagePicker {
    /// A closed selector.
    #[cfg(test)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the list of languages is open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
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
        self.drag = None;
    }

    /// Handles a key while the selector has the focus or its list is open. Returns the language
    /// the player chose, if any. While the list is open it takes every key.
    pub fn on_action(&mut self, action: Nav, current: Locale) -> Option<Locale> {
        if let Some(index) = self.open {
            return self.on_open_action(index, action);
        }
        match action {
            Nav::Left => Some(shifted(current, false)),
            Nav::Right => Some(shifted(current, true)),
            Nav::Select => {
                self.open_at(current);
                None
            }
            Nav::Up
            | Nav::Down
            | Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::Back
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules => None,
        }
    }

    fn on_open_action(&mut self, index: usize, action: Nav) -> Option<Locale> {
        let languages = Locale::offered();
        let len = languages.len();
        match action {
            Nav::Up => self.open = Some(step(index, len, false)),
            Nav::Down => self.open = Some(step(index, len, true)),
            Nav::Select => {
                self.open = None;
                return languages.get(index).copied();
            }
            Nav::Back => self.open = None,
            Nav::Left
            | Nav::Right
            | Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules => {}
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
        let shown = self.metrics();
        if let Some(offset) =
            scrollbar::handle_mouse(event, self.spots.track, shown, &mut self.drag)
        {
            self.scroll_to(offset, index);
            return Pointed::Handled;
        }
        let cell = (event.column, event.row);
        let over = self
            .spots
            .entries
            .iter()
            .position(|entry| contains(*entry, cell));
        if event.kind == MouseEventKind::Moved {
            self.open = over
                .map(|index| self.spots.list_offset + index)
                .or(self.open);
        } else if left_press(event).is_some() {
            return self.on_open_press(over, cell);
        }
        Pointed::Handled
    }

    fn metrics(&self) -> Metrics {
        Metrics {
            total: Locale::offered().len(),
            view: self.spots.entries.len(),
            offset: self.spots.list_offset,
        }
    }

    /// Shows the list from `offset` on. The highlight goes along to the nearest shown language,
    /// because the next draw would scroll back to one that is out of view.
    fn scroll_to(&mut self, offset: usize, highlighted: usize) {
        let last = offset + self.spots.entries.len().saturating_sub(1);
        self.offset = offset;
        self.open = Some(highlighted.clamp(offset, last));
    }

    fn on_open_press(&mut self, over: Option<usize>, cell: (u16, u16)) -> Pointed {
        match over.and_then(|index| {
            Locale::offered()
                .get(self.spots.list_offset + index)
                .copied()
        }) {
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
