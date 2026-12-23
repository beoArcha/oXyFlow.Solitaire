use super::super::App;
use super::super::screen::Active;
use crate::headless::targets::Target;

impl App {
    /// Everything a click reaches by name on the last drawn frame, following the way a mouse event
    /// takes through the application: nothing under a window that takes the mouse is listed.
    pub fn targets(&self) -> Vec<Target> {
        if self.mouse_waits() || self.quit_asked.is_some() || self.modal_takes_mouse() {
            return Vec::new();
        }
        match self.active() {
            Active::Board(board) => board.dev_targets(),
            Active::MainMenu(_)
            | Active::GameSelect(_)
            | Active::Settings(_)
            | Active::Stats(_)
            | Active::Achievements(_) => Vec::new(),
        }
    }

    /// Whether the mouse does nothing now: below the minimum size, or while a search without its
    /// progress dialog owns the input.
    fn mouse_waits(&self) -> bool {
        self.too_small() || (self.search.is_some() && self.modal.is_none())
    }

    /// Whether the open window takes every mouse event; a docked one leaves the screen beside it.
    fn modal_takes_mouse(&self) -> bool {
        self.modal.is_some() && self.dock_split().is_none()
    }
}
