//! The auto-finish clock of the board: runs once per event, while the board is shown with no modal.

use super::App;
use crate::action::Screen;
use crate::effect::Effect;

impl App {
    pub(super) fn advance_finish(&mut self) -> Effect {
        if self.screen != Screen::Board
            || self.overlays.modal.is_some()
            || self.overlays.quit_asked.is_some()
        {
            return Effect::None;
        }
        self.screens
            .board
            .advance(self.now, self.settings.auto_finish)
    }
}
