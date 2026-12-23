//! The guide as a window: the same content the side panel shows, laid out for the window, and
//! opening it on a screen too narrow for the panel.

use ratatui::layout::Rect;
use ratatui::text::Line;

use super::BoardScreen;
use crate::dialog::DialogRequest;
use crate::layout::Class;
use crate::screens::{Effect, ViewCtx};
use crate::theme::Token;
use crate::widgets::guide::{self, Guide};

impl BoardScreen {
    /// Every line of the guide, laid out in `width` columns; empty without a game.
    pub fn guide_lines(&self, width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
        let (Some(session), Some(facts)) = (self.session(), self.facts(ctx.now, ctx.glyphs)) else {
            return Vec::new();
        };
        let game = facts.lines(ctx.theme.style(Token::Text, Token::Surface));
        let guidance = self.guidance();
        let wins = self.win_lines();
        let guide = Guide {
            variant: session.variant(),
            usable: guidance.as_ref().map_or(&[][..], |g| &g.usable),
            undo_allowed: self.undo_allowed,
            game: &game,
            wins: &wins,
            listed: &[],
        };
        guide::window_lines(&guide, width, ctx)
    }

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
