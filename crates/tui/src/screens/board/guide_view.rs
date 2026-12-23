//! The guide as a window: the same content the side panel shows, laid out for the window, and
//! opening it on a screen too narrow for the panel.

use ratatui::layout::Rect;

use super::BoardScreen;
use crate::dialog::DialogRequest;
use crate::layout::Class;
use crate::screens::Effect;

impl BoardScreen {
    /// Whether the screen is too narrow for the side panel, so the guide opens as a window.
    pub(super) fn panel_unavailable(&self) -> bool {
        self.drawn.chrome.class == Class::Compact
    }

    /// The screen rectangle the board was last drawn in, or the default size before any draw.
    pub(crate) fn screen(&self) -> Rect {
        self.drawn.screen
    }

    pub(super) fn open_guide_window(&self) -> Effect {
        Effect::Open(DialogRequest::Guide)
    }
}
