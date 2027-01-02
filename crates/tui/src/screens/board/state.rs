//! The state of the board screen: the running game, its clock and the controller, the screen the
//! last draw left, and the plain reads and small updates the application makes on them. The
//! behaviour is in `mod.rs` and its sibling modules.

use std::time::Duration;

use oxysol_core::{HintKnowledge, Move, PileRef, Session, Variant};
use ratatui::layout::Rect;

use super::assist::AssistTally;
use super::choices::Choice;
use super::controls;
use super::cursor::Cursor;
use super::finish::Finishing;
use super::mouse::Pointer;
use super::win_told::WinPart;
use super::winnable::{Question, WorkTarget};
use crate::audio::SoundCue;
use crate::caps::ColorDepth;
use crate::clock::{GameClock, Instant};
use crate::game_ui::family_ui;
use crate::layout::{self, BoardGeometry};
use crate::settings::{Aids, CardSizeSetting, CarryNavigation, InterfaceSize, Settings};
use crate::solver::{DealCheck, Win};
use crate::storage::GameId;
use crate::theme::Theme;
use crate::view::ViewCtx;
use crate::widgets::moves::PanelMap;

/// Fallback terminal size assumed before the first draw or resize event.
const DEFAULT_SCREEN: Rect = Rect::new(0, 0, 120, 40);

/// Cards picked up, waiting for a target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Pick {
    pub(super) source: PileRef,
    pub(super) count: u8,
    /// Bottom-based index when picking one buried card via merci; `None` for normal top/run picks.
    pub(super) extract_index: Option<u8>,
    pub(super) choices: Vec<Choice>,
}

/// How a game is taken over by [`BoardScreen::begin`]: its history id, the playing time so far and
/// its undo mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Start {
    pub id: Option<GameId>,
    pub elapsed: Duration,
    pub undo_allowed: bool,
}

/// The board as the last draw left it: the aids the player sees, the values that placed the
/// screen, and the split and the piles they made. An event reads this one value, so a click meets
/// the screen the player saw even when a setting changed after that draw.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Drawn {
    /// The aids as they were drawn, with the waste key as it works now
    /// (see [`Settings::effective_waste_key`]).
    pub(super) aids: Aids,
    pub(super) carry_navigation: CarryNavigation,
    pub(super) card_size: CardSizeSetting,
    pub(super) interface_size: InterfaceSize,
    pub(super) low_vision: bool,
    pub(super) reduced_motion: bool,
    pub(super) aura_rings: u16,
    pub(super) unicode: bool,
    /// The theme with the table colour of the player, which the field is drawn in.
    pub(super) felt: Theme,
    pub(super) screen: Rect,
    pub(super) chrome: layout::Chrome,
    /// The piles of the session as the draw placed them; `None` without a game.
    pub(super) geometry: Option<BoardGeometry>,
}

impl Default for Drawn {
    fn default() -> Self {
        let settings = Settings::default();
        let screen = DEFAULT_SCREEN;
        let chrome = layout::chrome_panels_for(
            screen,
            settings.guide_panel,
            settings.moves_panel,
            false,
            settings.interface_size,
        );
        let mut aids = settings.aids();
        aids.waste_key = settings.effective_waste_key();
        Self {
            aids,
            carry_navigation: settings.carry_navigation,
            card_size: settings.card_size,
            interface_size: settings.interface_size,
            low_vision: settings.low_vision,
            reduced_motion: settings.reduced_motion,
            aura_rings: settings.aura_rings(),
            unicode: true,
            felt: Theme::new(settings.theme, ColorDepth::TrueColor),
            screen,
            chrome,
            geometry: None,
        }
    }
}

/// Where the solver work lines of the board were drawn last: a click on one stops its check.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct WorkHits {
    pub deal: Option<Rect>,
    pub here: Option<Rect>,
}

/// The game being played, its history id, its clock and the state of the controller.
pub struct BoardScreen {
    pub(super) session: Option<Session>,
    pub(super) game_id: Option<GameId>,
    pub(super) clock: GameClock,
    pub(super) cursor: Cursor,
    pub(super) pick: Option<Pick>,
    pub(super) hint: Option<Move>,
    pub(super) hint_cycle: Vec<Move>,
    pub(super) hint_index: usize,
    pub(super) no_win: bool,
    pub(super) status: Option<super::status::StatusNote>,
    pub(super) hint_note: bool,
    pub(super) hint_sync_failed: Option<HintKnowledge>,
    pub(super) undo_allowed: bool,
    pub(super) restarts: u32,
    pub(super) assist: AssistTally,
    pub(super) deal: DealCheck,
    pub(super) here: DealCheck,
    pub(super) deal_win: Option<Win>,
    pub(super) here_win: Option<Win>,
    /// What the status line told last about a win; it outlives the note, which every key clears.
    pub(super) win_told: Option<(Question, WinPart)>,
    pub(super) work_started: Option<Instant>,
    pub(super) deal_started: Option<Instant>,
    pub(super) here_started: Option<Instant>,
    pub(super) work_now: Instant,
    pub(super) work_frame: usize,
    pub(super) work_hits: WorkHits,
    pub(super) work_stop: Option<WorkTarget>,
    pub(super) panel_focus: Option<usize>,
    pub(super) drawn: Drawn,
    pub(super) forced: Option<Vec<Move>>,
    pub(super) finishing: Option<Finishing>,
    pub(super) declined: bool,
    pub(super) cues: Vec<SoundCue>,
    pub(super) dirty: bool,
    pub(super) covered: bool,
    pub(super) other_pane_focused: bool,
    pub(super) pointer: Pointer,
    /// The buttons of the `Do:` and `Now:` rows as drawn last.
    pub(super) buttons: controls::Buttons,
    /// The active entries of the possible moves panel as drawn last.
    pub(super) moves_map: PanelMap,
}

impl BoardScreen {
    /// A board without a game, its solver work clock at `now`.
    pub fn new(now: Instant) -> Self {
        Self {
            session: None,
            game_id: None,
            clock: GameClock::stopped(Duration::ZERO),
            cursor: Cursor {
                pile: PileRef::Stock,
                depth: 1,
            },
            pick: None,
            hint: None,
            hint_cycle: Vec::new(),
            hint_index: 0,
            no_win: false,
            status: None,
            hint_note: false,
            hint_sync_failed: None,
            undo_allowed: true,
            restarts: 0,
            assist: AssistTally::default(),
            deal: DealCheck::Unchecked,
            here: DealCheck::Unchecked,
            deal_win: None,
            here_win: None,
            win_told: None,
            work_started: None,
            deal_started: None,
            here_started: None,
            work_now: now,
            work_frame: 0,
            work_hits: WorkHits::default(),
            work_stop: None,
            panel_focus: None,
            drawn: Drawn::default(),
            forced: None,
            finishing: None,
            declined: false,
            cues: Vec::new(),
            dirty: false,
            covered: false,
            other_pane_focused: false,
            pointer: Pointer::default(),
            buttons: controls::Buttons::default(),
            moves_map: PanelMap::default(),
        }
    }
}

impl BoardScreen {
    /// Tells the header what is known about the running deal; what was told about an earlier win of
    /// it is forgotten.
    pub fn set_deal(&mut self, deal: DealCheck) {
        self.deal = deal;
        self.deal_win = None;
        if deal != DealCheck::Checking {
            self.deal_started = None;
        }
    }

    /// What the header says about the running deal.
    pub fn deal(&self) -> DealCheck {
        self.deal
    }

    /// Marks the chosen-deal check as started at `now`.
    pub fn start_deal_work(&mut self, now: Instant) {
        self.deal_started = Some(now);
    }

    /// Marks the position check as started at `now`.
    pub fn start_here_work(&mut self, now: Instant) {
        self.here_started = Some(now);
    }

    /// The work line click that is waiting for the application to stop its check.
    pub fn take_work_stop(&mut self) -> Option<WorkTarget> {
        self.work_stop.take()
    }

    /// Whether undo and redo are allowed in the running game.
    pub fn undo_allowed(&self) -> bool {
        self.undo_allowed
    }

    /// Restarts counted in the running game: only a game without undo counts them.
    pub fn restarts(&self) -> u32 {
        self.restarts
    }

    /// Sets the restart count of a game taken over from the saved one.
    pub fn set_restarts(&mut self, restarts: u32) {
        self.restarts = restarts;
    }

    /// Records how copying the deal ended, for the status line, until the next action.
    pub fn announce_copy(&mut self, variant: Variant, seed: u64, copied: bool) {
        self.status = Some(super::status::StatusNote::SeedCopy {
            deal: crate::clipboard::format_deal(variant, seed),
            copied,
        });
    }

    /// Records how exporting the game ended, for the status line, until the next action. A failure
    /// keeps only that it failed: the cause is in the log.
    pub fn announce_export(&mut self, name: Option<String>) {
        self.status = Some(match name {
            Some(name) => super::status::StatusNote::Exported(name),
            None => super::status::StatusNote::ExportFailed,
        });
    }

    /// Makes the hint of the running session follow the settings in effect.
    pub fn sync_hint_knowledge(&mut self, settings: &Settings) {
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let wanted = settings.hint_knowledge();
        if session.hint_knowledge() == wanted {
            self.hint_sync_failed = None;
            return;
        }
        if self.hint_sync_failed == Some(wanted) {
            return;
        }
        match session.set_hint_knowledge(wanted) {
            Ok(()) => {
                self.hint_sync_failed = None;
                self.hint_cycle.clear();
                self.hint_index = 0;
            }
            Err(error) => {
                self.hint_sync_failed = Some(wanted);
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "the hint knowledge could not be applied; the history could not be replayed"
                );
                self.set_message(super::status::RESUME_FAILED);
            }
        }
    }

    /// The running session, if a game was started.
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// The history id of the running game, if it could be recorded.
    pub fn game_id(&self) -> Option<GameId> {
        self.game_id
    }

    /// Playing time up to `now`.
    pub fn elapsed(&self, now: Instant) -> Duration {
        self.clock.elapsed(now)
    }

    #[cfg(test)]
    pub(crate) fn work_now(&self) -> Instant {
        self.work_now
    }

    /// Whether the clock is counting.
    pub fn clock_running(&self) -> bool {
        self.clock.is_running()
    }

    /// Whether a card is picked up (Esc puts it back before it does anything else).
    pub fn carrying(&self) -> bool {
        self.pick.is_some()
    }

    /// Stops the clock (a modal opened).
    pub fn pause_clock(&mut self, now: Instant) {
        self.clock.pause(now);
    }

    /// Continues the clock (the modal closed) while a game is running and not yet won.
    pub fn resume_clock(&mut self, now: Instant) {
        if self.session.is_some() && !self.is_won() {
            self.clock.resume(now);
        }
    }

    /// Tells the board how large the terminal is; the next draw places the screen again.
    pub fn resize(&mut self, width: u16, height: u16) {
        self.drawn.screen = Rect::new(0, 0, width, height);
    }

    /// Hides the cards while the game is paused.
    pub fn set_covered(&mut self, covered: bool) {
        self.covered = covered;
    }

    /// Records whether a docked pane holds the focus, so the board keeps its cursor and its
    /// picked run but draws no card focus and no focused moves entry.
    pub fn set_other_pane_focused(&mut self, focused: bool) {
        self.other_pane_focused = focused;
    }

    /// The sound cues emitted since the last call, oldest first.
    pub fn take_cues(&mut self) -> Vec<SoundCue> {
        std::mem::take(&mut self.cues)
    }

    /// Whether the session changed since the last call; the application then saves the game.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// The localization key of the status message, if one is shown.
    pub fn status_key(&self) -> Option<&'static str> {
        self.status
            .as_ref()
            .and_then(super::status::StatusNote::status_key)
    }

    /// The screen as it is drawn now: the aids, the values that place the board, and the split and
    /// the piles those make. `draw` keeps this one value for the keys and the mouse, so the screen
    /// they work on is the screen the player saw.
    pub(super) fn place(&self, area: Rect, ctx: &ViewCtx<'_>) -> Drawn {
        let settings = ctx.settings;
        let felt = ctx.theme.with_table(settings.table_colour);
        let mut aids = settings.aids();
        aids.waste_key = settings.effective_waste_key();
        let panels = !self.covered;
        let chrome = layout::chrome_panels_for(
            area,
            panels && aids.guide_panel,
            panels && aids.moves_panel,
            felt.field_edge(),
            settings.interface_size,
        );
        let geometry = self.session.as_ref().map(|session| {
            layout::compute_for_scale(
                family_ui(session.variant().family()).board,
                session.variant(),
                &session.game().piles(),
                layout::Room {
                    area: chrome.body,
                    margin: settings.aura_rings(),
                },
                settings.card_size.size(),
                settings.low_vision,
                settings.interface_size,
            )
        });
        Drawn {
            aids,
            carry_navigation: settings.carry_navigation,
            card_size: settings.card_size,
            interface_size: settings.interface_size,
            low_vision: settings.low_vision,
            reduced_motion: settings.reduced_motion,
            aura_rings: settings.aura_rings(),
            unicode: ctx.glyphs.unicode,
            felt,
            screen: area,
            chrome,
            geometry,
        }
    }

    pub(crate) fn chrome_at(&self, area: Rect, ctx: &ViewCtx<'_>) -> layout::Chrome {
        self.place(area, ctx).chrome
    }

    /// The interface size step the board of the running game resolves at `area` with the settings
    /// of `ctx`, computed fresh; `None` without a game.
    pub(crate) fn scale_at(&self, area: Rect, ctx: &ViewCtx<'_>) -> Option<InterfaceSize> {
        self.place(area, ctx)
            .geometry
            .map(|geometry| geometry.scale)
    }
}
