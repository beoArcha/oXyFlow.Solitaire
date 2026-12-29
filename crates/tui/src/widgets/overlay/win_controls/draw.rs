//! Drawing of the win-screen volume row and of the muted texts.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Paragraph, Wrap};

use super::super::win_sound::WinState;
use super::labels::slider_text;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::sound_row;

pub(in crate::widgets::overlay) fn draw_slider_row(
    frame: &mut Frame,
    area: Rect,
    win: &WinState,
    focused: bool,
    ctx: &ViewCtx<'_>,
) {
    let active = win.sound_controls_active();
    let text = slider_text(win, focused, ctx.glyphs.unicode, area.width);
    let style: Style = if active && focused && !ctx.keys_covered {
        ctx.theme.focus()
    } else if active {
        ctx.theme.surface()
    } else {
        ctx.theme.style(Token::TextMuted, Token::Surface)
    };
    sound_row::draw(frame, area, &text, style, active, ctx);
}

pub(in crate::widgets::overlay) fn draw_muted_wrapped(
    frame: &mut Frame,
    area: Rect,
    text: &str,
    ctx: &ViewCtx<'_>,
) {
    frame.render_widget(
        Paragraph::new(text)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true })
            .style(ctx.theme.style(Token::TextMuted, Token::Surface)),
        area,
    );
}
