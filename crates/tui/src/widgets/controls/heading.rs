//! The three headings, all in bold accent and told apart by their place: the title of a screen is
//! centred in its first row, the title of a window stands in the top border, and the title of a
//! section stands at the left edge of what it heads.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::Ground;
use crate::theme::Token;
use crate::view::ViewCtx;

fn style(ground: Ground, ctx: &ViewCtx<'_>) -> Style {
    ctx.theme
        .style(Token::Accent, ground.token())
        .add_modifier(Modifier::BOLD)
}

/// Draws the title of a screen in `row`.
pub fn draw_screen_title(frame: &mut Frame, row: Rect, title: &str, ctx: &ViewCtx<'_>) {
    let line = Line::styled(title, style(Ground::Screen, ctx)).centered();
    frame.render_widget(Paragraph::new(line), row);
}

/// The title of a window, for the left end of its top border.
pub fn window_title(title: &str, ctx: &ViewCtx<'_>) -> Line<'static> {
    Line::styled(format!(" {title} "), style(Ground::Window, ctx))
}

/// Draws the title of a section in `row`, which starts where the text of the section starts.
pub fn draw_section(frame: &mut Frame, row: Rect, title: &str, ground: Ground, ctx: &ViewCtx<'_>) {
    frame.render_widget(Paragraph::new(Line::styled(title, style(ground, ctx))), row);
}
