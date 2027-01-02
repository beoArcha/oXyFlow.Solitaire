//! Opening a win celebration screen by id for developer inspection without winning the game.

use std::time::Duration;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use thiserror::Error;

use super::play::{DialogRefusal, dialog_refusal, screen_name};
use super::{App, Modal};
use crate::action::Screen;
use crate::celebration::{self, CelebrationId};
use crate::clock::Instant;
use crate::glyphs;
use crate::widgets::overlay::{self, BoardView, PersonalBest, WinDialog, WinState, WinSummary};
use crate::widgets::too_small::{MIN_HEIGHT, MIN_WIDTH};

/// Why the shell did not open a requested win celebration preview. Every variant leaves the
/// screen, the game, its counters, saves, picker and frame as they were.
#[derive(Debug, Error)]
pub enum WinRefusal {
    #[error(
        "the terminal is smaller than the game's minimum of {MIN_WIDTH}x{MIN_HEIGHT}; no win can be shown on it"
    )]
    TooSmall,
    #[error("no game is running")]
    NoGame,
    #[error("win works only on the board; {screen} is shown now")]
    NotOnBoard { screen: &'static str },
    #[error("the quit question is open; answer it first")]
    QuitAsked,
    #[error("the game is paused; close the pause dialog first")]
    Paused,
    #[error("the {dialog} is open; it has to be closed first")]
    Dialog { dialog: &'static str },
}

impl From<DialogRefusal> for WinRefusal {
    fn from(refusal: DialogRefusal) -> Self {
        match refusal {
            DialogRefusal::Paused => Self::Paused,
            DialogRefusal::Open(dialog) => Self::Dialog { dialog },
        }
    }
}

impl App {
    /// Opens the real win screen for `id` over the running game without changing victory state,
    /// statistics, history, achievements, saves, export or the celebration picker.
    pub fn show_win(&mut self, id: CelebrationId, now: Instant) -> Result<(), WinRefusal> {
        self.refuse_win()?;
        self.now = now;
        self.view.clear_pointer();
        self.events.advance(now);
        self.open_win_celebration(id);
        self.after_input();
        Ok(())
    }

    fn refuse_win(&self) -> Result<(), WinRefusal> {
        if self.too_small() {
            return Err(WinRefusal::TooSmall);
        }
        if self.screen != Screen::Board {
            return Err(WinRefusal::NotOnBoard {
                screen: screen_name(self.screen),
            });
        }
        if self.screens.board.session().is_none() {
            return Err(WinRefusal::NoGame);
        }
        if self.overlays.quit_asked.is_some() {
            return Err(WinRefusal::QuitAsked);
        }
        if let Some(modal) = self.overlays.modal.as_ref() {
            return Err(dialog_refusal(modal).into());
        }
        Ok(())
    }

    /// Renders one frame of `id` at `elapsed` into a buffer cropped to the win dialog rectangle,
    /// without mutating application state.
    pub(crate) fn render_win_dialog(&self, id: CelebrationId, elapsed: Duration) -> Option<Buffer> {
        let (cols, rows) = self.view.area().unwrap_or((MIN_WIDTH, MIN_HEIGHT));
        let area = Rect::new(0, 0, cols.max(MIN_WIDTH), rows.max(MIN_HEIGHT));
        let ctx = self.view.ctx(
            &self.settings,
            &self.services,
            &self.saves,
            &self.events,
            self.now,
        );
        let spec = celebration::spec(id);
        let mut focus = 0;
        let mut win = WinState::open(spec.frames, self.now, &self.settings, ctx.audio_status)
            .at_pace(spec.pace);
        win.tick(self.now + elapsed, &mut focus);
        let modal = Modal::Win(WinDialog {
            focus,
            summary: WinSummary::default(),
            best: PersonalBest::default(),
            celebration: id,
            win,
        });
        let rect = overlay::rect_for(
            area,
            &modal,
            self.settings.help_dock,
            self.settings.interface_size,
        )?;
        let mut terminal = Terminal::new(TestBackend::new(area.width, area.height)).ok()?;
        terminal
            .draw(|frame| {
                overlay::draw(frame, area, &modal, &BoardView::None, &ctx);
                if !self.view.glyphs.unicode {
                    glyphs::make_signs_plain(frame.buffer_mut());
                }
            })
            .ok()?;
        Some(crop_buffer(terminal.backend().buffer(), rect))
    }
}

fn crop_buffer(source: &Buffer, rect: Rect) -> Buffer {
    let clamped = rect.intersection(source.area);
    let mut out = Buffer::empty(Rect::new(0, 0, clamped.width, clamped.height));
    for dy in 0..clamped.height {
        for dx in 0..clamped.width {
            out[(dx, dy)] = source[(clamped.x + dx, clamped.y + dy)].clone();
        }
    }
    out
}
