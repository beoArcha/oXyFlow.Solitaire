//! The latest earned achievement in a corner: its icon and localized name, shown whole or not
//! at all, right aligned in the rectangle it is handed. Information only: no focus, no click.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::ViewCtx;
use crate::widgets::text::width as text_width;

/// Draws the latest achievement at the right end of `area` when its whole text fits there.
pub(crate) fn draw_right(frame: &mut Frame, area: Rect, style: Style, ctx: &ViewCtx<'_>) {
    let Some(latest) = ctx.latest_achievement else {
        return;
    };
    let text = latest.text(ctx.glyphs);
    if text_width(&text) > usize::from(area.width) {
        return;
    }
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Right),
        area,
    );
}
