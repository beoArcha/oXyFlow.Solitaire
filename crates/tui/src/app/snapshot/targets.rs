use super::super::App;
use super::super::screen::Active;
use crate::headless::regions::Regions;
use crate::headless::targets::Target;
use crate::screens::ViewCtx;

impl App {
    /// Everything a click on the screen reaches by name on the last drawn frame, following the way
    /// a mouse event takes through the application: nothing is listed while a window takes the mouse.
    pub fn targets(&self) -> Vec<Target> {
        if self.mouse_waits() || self.quit_asked.is_some() || self.modal_takes_mouse() {
            return Vec::new();
        }
        let mut regions = Regions::default();
        let active = self.active();
        let footer = active.dev_footer().filter(|_| !self.modal_takes_keys());
        if let Some(footer) = footer {
            regions.footer(footer);
        }
        active.dev_regions(&view_ctx!(self), &mut regions);
        let mut targets = match active {
            Active::Board(board) => board.dev_targets(),
            Active::MainMenu(_)
            | Active::GameSelect(_)
            | Active::Settings(_)
            | Active::Stats(_)
            | Active::Achievements(_) => Vec::new(),
        };
        targets.extend(regions.targets());
        targets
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
