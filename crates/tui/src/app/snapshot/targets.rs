use super::super::screen::Active;
use super::super::{App, Modal};
use crate::headless::regions::Regions;
use crate::headless::targets::Target;
use crate::screens::ViewCtx;
use crate::widgets::overlay::targets::{Shown, dev_regions, docked_regions};
use crate::widgets::too_small;

impl App {
    /// Everything a click reaches by name on the last drawn frame, following the way a mouse event
    /// takes through the application: nothing under a window that takes the mouse is listed.
    pub fn targets(&self) -> Vec<Target> {
        let mut regions = Regions::default();
        if let Some(focus) = self.quit_asked {
            self.quit_regions(focus, &mut regions);
            return regions.targets();
        }
        if self.mouse_waits() {
            return Vec::new();
        }
        let active = self.active();
        let footer = if self.modal_takes_keys() {
            Some(&self.modal_footer)
        } else {
            active.dev_footer()
        };
        if let Some(footer) = footer {
            regions.footer(footer);
        }
        if self.window_regions(&mut regions) {
            return regions.targets();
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

    fn quit_regions(&self, focus: usize, regions: &mut Regions) {
        if self.too_small() {
            let [yes, no] = too_small::quit_buttons(self.screen_rect());
            regions.button("yes", yes);
            regions.button("no", no);
        } else {
            self.centred_regions(&self.quit_question(focus), regions);
        }
    }

    /// Names the places of the open window. Returns whether it takes every mouse event; a docked
    /// one leaves the screen beside it.
    fn window_regions(&self, regions: &mut Regions) -> bool {
        let Some(modal) = &self.modal else {
            return false;
        };
        if let Some(rect) = self.dock_button_rect() {
            regions.button("help_window.dock", rect);
        }
        match (self.dock_split(), modal) {
            (Some((rect, _)), Modal::Help(help)) => {
                docked_regions(help, rect, regions);
                false
            }
            (Some(_) | None, _) => {
                self.centred_regions(modal, regions);
                true
            }
        }
    }

    fn centred_regions(&self, modal: &Modal, regions: &mut Regions) {
        let shown = Shown {
            area: self.screen_rect(),
            board: &self.screens.board,
            now: self.now,
            size: self.settings.interface_size,
            solver_works: self.board_work_runs(),
        };
        dev_regions(modal, &shown, regions);
    }
}
