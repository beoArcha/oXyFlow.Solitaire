//! The board screen: the running game, its clock and the controller — the cursor, picking and
//! dropping, and the commands. The state it keeps is in `state.rs`, the drawing in `view.rs`; every
//! rule comes from the engine through `Session`, the screen only turns keys into moves.

mod assist;
mod choices;
mod close_gaps_slot;
mod commands;
#[cfg(feature = "dev")]
mod control_targets;
mod controls;
mod counters;
mod cursor;
mod finish;
mod guidance;
mod guidance_parts;
mod guide_view;
mod header;
mod hint;
mod latest;
mod marks;
mod mouse;
mod moves;
mod moves_panel;
mod moves_reasons;
mod now;
#[cfg(feature = "dev")]
mod play_code;
mod redeal_slot;
mod rows;
mod state;
mod status;
#[cfg(feature = "dev")]
mod targets;
#[cfg(test)]
mod tests;
mod view;
mod win_told;
mod window_views;
mod winnable;
mod zoom;

use std::time::Duration;

use oxysol_core::Session;
use ratatui::Frame;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::Rect;

use self::assist::AssistTally;
use self::cursor::Cursor;
use self::mouse::Pointer;
#[cfg(feature = "dev")]
pub use self::play_code::PlayError;
pub(in crate::screens::board) use self::state::Pick;
use self::state::WorkHits;
pub use self::state::{BoardScreen, Start};
pub(crate) use self::status::RESUME_FAILED;
pub(crate) use self::winnable::NO_CHECK;
pub use self::winnable::{Question, WorkTarget};
use crate::action::{Action, BoardCommand, BoardInput, Nav};
use crate::clock::{GameClock, Instant};
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::settings::Aid;
use crate::solver::DealCheck;
use crate::view::ViewCtx;
use crate::widgets::pile::Marks;

/// The request to show the guide panel when it is hidden and to hide it when it is shown, saved
/// with the settings for all games.
fn toggle_guide(ctx: &ViewCtx<'_>) -> Effect {
    Effect::Apply(
        ctx.settings
            .with_aids(Aid::GuidePanel.toggled(&ctx.settings.aids())),
    )
}

impl BoardScreen {
    /// Takes over `session`, continuing from `elapsed`, and starts the clock at `now`.
    /// `undo_allowed` is the undo mode of the game: `false` rejects undo and redo.
    pub fn begin(&mut self, session: Session, start: Start, now: Instant) {
        let Start {
            id,
            elapsed,
            undo_allowed,
        } = start;
        self.cursor = Cursor::initial(&session.game().piles());
        self.session = Some(session);
        self.game_id = id;
        self.clock = GameClock::stopped(elapsed);
        self.clock.resume(now);
        self.finishing = None;
        self.cues.clear();
        self.pointer = Pointer::default();
        self.status = None;
        self.hint_sync_failed = None;
        self.undo_allowed = undo_allowed;
        self.restarts = 0;
        self.assist = AssistTally::default();
        self.deal = DealCheck::Unchecked;
        self.here = DealCheck::Unchecked;
        self.deal_win = None;
        self.here_win = None;
        self.win_told = None;
        self.work_started = None;
        self.deal_started = None;
        self.here_started = None;
        self.work_frame = 0;
        self.work_hits = Default::default();
        self.work_stop = None;
        self.settle();
    }

    /// Back to the dealt position of the same seed with an empty history and a zeroed clock.
    /// Returns whether the restart was counted, which it is in a game without undo only.
    pub fn restart(&mut self, now: Instant) -> bool {
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        let moves_applied = session.moves_made() > 0;
        session.restart();
        self.cursor = Cursor::initial(&session.game().piles());
        self.pointer = Pointer::default();
        self.finishing = None;
        self.assist.restarted(moves_applied);
        self.set_here(DealCheck::Unchecked);
        self.work_hits = Default::default();
        self.work_stop = None;
        self.clock = GameClock::stopped(Duration::ZERO);
        self.clock.resume(now);
        self.settle();
        self.announce_event(status::RESTARTED);
        let counted = !self.undo_allowed;
        if counted {
            self.restarts = self.restarts.saturating_add(1);
        }
        counted
    }

    /// The highlights of the cursor, the picked run and its targets, and the hint.
    pub fn marks(&self) -> Marks {
        let Some(session) = &self.session else {
            return Marks::default();
        };
        let game = session.game();
        let piles = game.piles();
        let mut marks = marks::build(&piles, &self.cursor, self.pick.as_ref(), self.hint);
        if self.other_pane_focused {
            marks.focus = None;
        }
        marks.blocked = marks::blocked(game, &piles);
        if !self.drawn.aids.target_marks {
            marks.targets.clear();
        }
        marks.completion = marks::completion(session.variant(), &piles);
        marks.reserve_count = marks::reserve_count(session.variant(), &piles);
        marks.hide_empty_tableau = marks::hide_empty_tableau(session.variant());
        marks
    }

    /// Whether the running game closes gaps in a grid and refills open slots from the stock.
    pub(super) fn is_refill_grid(&self) -> bool {
        self.session.as_ref().is_some_and(|session| {
            session.variant().spec().stock == oxysol_core::StockKind::RefillGrid
        })
    }

    /// Handles a key press mapped to `action`; the effect is for the application to apply.
    pub fn handle(
        &mut self,
        _key: &KeyEvent,
        action: Option<BoardInput>,
        ctx: &ViewCtx<'_>,
    ) -> Effect {
        self.sync_hint_knowledge(ctx.settings);
        self.drawn.carry_navigation = ctx.settings.carry_navigation;
        match action {
            Some(BoardInput::Command(BoardCommand::Guide)) if self.panel_unavailable() => {
                self.open_guide_window()
            }
            Some(BoardInput::Command(BoardCommand::Guide)) => toggle_guide(ctx),
            Some(BoardInput::Nav(Nav::Help)) => Effect::Open(DialogRequest::Help),
            Some(BoardInput::Nav(Nav::Rules)) => Effect::HowToPlay,
            Some(BoardInput::Command(BoardCommand::Options)) => {
                Effect::Open(DialogRequest::QuickOptions)
            }
            Some(BoardInput::Command(BoardCommand::Moves)) if self.panel_unavailable() => {
                self.open_moves_window()
            }
            Some(BoardInput::Command(BoardCommand::Moves)) => moves_panel::toggle_moves(ctx),
            Some(action) => self
                .panel_key(action)
                .unwrap_or_else(|| self.dispatch(action)),
            None => Effect::None,
        }
    }

    /// Draws the board screen.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        self.sync_hint_knowledge(ctx.settings);
        self.sync_work_clock(ctx.now);
        self.drawn = self.place(area, ctx);
        let (buttons, moves_map, hits) = view::draw(frame, self, ctx);
        self.buttons = buttons;
        self.moves_map = moves_map;
        self.work_hits = WorkHits {
            deal: (self.deal == DealCheck::Checking)
                .then_some(hits.deal)
                .flatten(),
            here: (self.here == DealCheck::Checking)
                .then_some(hits.here)
                .flatten(),
        };
    }

    /// The action of the `Do:` or `Now:` button under `cell`, if any.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        self.buttons.action_at(cell)
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_state(&self) -> DevBoard {
        DevBoard {
            now: self.guidance().map(|guidance| guidance.now),
            event: self
                .event(self.work_now)
                .map(|event| (event.text, matches!(event.tone, status::Tone::Error))),
            panel_focus: self.panel_focus,
            covered: self.covered,
            finishing: self.finishing.is_some(),
        }
    }
}

#[cfg(feature = "dev")]
#[derive(Debug, Clone)]
pub(crate) struct DevBoard {
    pub now: Option<String>,
    pub event: Option<(String, bool)>,
    pub panel_focus: Option<usize>,
    pub covered: bool,
    pub finishing: bool,
}
