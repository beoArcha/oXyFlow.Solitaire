//! Drawing of the win-screen sound controls and the buttons beside them.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::super::dialog::{self, Button};
use super::super::win_sound::WinState;
use super::labels::slider_text;
use crate::screens::ViewCtx;
use crate::theme::Token;
use crate::widgets::sound_row;

pub(in crate::widgets::overlay) fn draw_inline_button(
    frame: &mut Frame,
    rect: Rect,
    button: &Button,
    active: bool,
    ctx: &ViewCtx<'_>,
) {
    let (left, right) = dialog::markers(ctx);
    let (text, style) = if button.focused && active {
        (
            format!("{left} {} {right}", button.label),
            ctx.theme.focused_button(),
        )
    } else if active {
        (format!("  {}  ", button.label), ctx.theme.surface())
    } else {
        (
            format!("  {}  ", button.label),
            ctx.theme.style(Token::TextMuted, Token::Surface),
        )
    };
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
        rect,
    );
}

pub(in crate::widgets::overlay) fn draw_slider_row(
    frame: &mut Frame,
    area: Rect,
    win: &WinState,
    focused: bool,
    ctx: &ViewCtx<'_>,
) {
    let active = win.sound_controls_active();
    let text = slider_text(win, focused, ctx.glyphs.unicode, area.width);
    let style: Style = if active && focused {
        ctx.theme.focus()
    } else if active {
        ctx.theme.surface()
    } else {
        ctx.theme.style(Token::TextMuted, Token::Surface)
    };
    let filled_style = if active {
        ctx.theme.style(Token::Accent, Token::Surface)
    } else {
        style
    };
    sound_row::draw(frame, area, &text, style, filled_style);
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
