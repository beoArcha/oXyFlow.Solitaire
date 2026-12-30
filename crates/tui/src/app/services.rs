//! External services and injected helpers backing [`App`](super::App).

use super::display::FullScreenState;
use super::priority::PriorityState;
use super::seasons::Calendar;
use crate::audio::Audio;
use crate::celebration::{CelebrationId, CelebrationPicker};
use crate::clipboard::{Clipboard, ClipboardError};
use crate::clock::{Date, Zone};
use crate::console::FontFacts;
use crate::events::SharedStorage;
use crate::export::{ExportError, ExportRequest, Exporter};
use crate::settings::{CelebrationFamilies, ProcessPriority};
use crate::solver::Solver;

/// External services and console controls supplied to `App` via [`Deps`](super::Deps).
pub(super) struct Services {
    pub(super) storage: SharedStorage,
    pub(super) audio: Box<dyn Audio>,
    pub(super) solver: Box<dyn Solver>,
    /// Exposed for the export-failure test double; production callers use [`Self::export`].
    pub(super) exporter: Box<dyn Exporter>,
    pub(super) full_screen: FullScreenState,
    clipboard: Box<dyn Clipboard>,
    seeds: Box<dyn FnMut() -> u64>,
    celebrations: CelebrationPicker,
    calendar: Calendar,
    priority: PriorityState,
}

impl Services {
    #[expect(
        clippy::too_many_arguments,
        reason = "constructs the single container of injected dependencies from Deps"
    )]
    pub(super) fn new(
        storage: SharedStorage,
        audio: Box<dyn Audio>,
        clipboard: Box<dyn Clipboard>,
        exporter: Box<dyn Exporter>,
        seeds: Box<dyn FnMut() -> u64>,
        celebrations: CelebrationPicker,
        solver: Box<dyn Solver>,
        calendar: Calendar,
        full_screen: FullScreenState,
        priority: PriorityState,
    ) -> Self {
        Self {
            storage,
            audio,
            solver,
            exporter,
            full_screen,
            clipboard,
            seeds,
            celebrations,
            calendar,
            priority,
        }
    }

    pub(super) fn next_seed(&mut self) -> u64 {
        (self.seeds)()
    }

    pub(super) fn copy_deal(
        &mut self,
        variant: oxysol_core::Variant,
        seed: u64,
    ) -> Result<(), ClipboardError> {
        self.clipboard
            .copy(&crate::clipboard::format_deal(variant, seed))
    }

    pub(super) fn export(&mut self, request: ExportRequest<'_>) -> Result<String, ExportError> {
        self.exporter.export(request)
    }

    pub(super) fn pick_celebration(&mut self, families: CelebrationFamilies) -> CelebrationId {
        self.celebrations.pick(families)
    }

    pub(super) fn today(&self) -> Option<Date> {
        self.calendar.today()
    }

    pub(super) fn zone(&self) -> Zone {
        self.calendar.zone()
    }

    pub(super) fn sync_priority(&mut self, setting: ProcessPriority) {
        self.priority.sync(setting);
    }

    pub(super) fn priority_setting_changed(&mut self, setting: ProcessPriority) {
        self.priority.setting_changed(setting);
    }

    pub(super) fn font_facts(&self) -> FontFacts {
        FontFacts {
            terminal: self.full_screen.facts.kind,
            card_font: self.full_screen.card_font,
            face: self.full_screen.face,
            cell_px: self.full_screen.font.cell_size(),
            size_fitted: self.full_screen.size_fitted,
            priority: self.priority.outcome,
            owns_window: self.full_screen.facts.owns_window,
            full_screen_active: self.full_screen.active,
        }
    }
}
