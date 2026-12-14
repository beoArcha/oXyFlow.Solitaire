use oxysol_core::Variant;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::super::rows::{Heading, Row, heading_text};
use super::Content;
use crate::screens::ViewCtx;
use crate::screens::focus::marker;
use crate::screens::game_ui::family_ui;
use crate::theme::Token;

const MARKS_WIDTH: usize = 6;
pub(super) const MARKS_OFFSET: u16 = 2;
pub(super) const MARKS_CELLS: u16 = 3;

pub(super) fn block_width(content: &Content<'_>) -> u16 {
    let widest = content
        .rows
        .iter()
        .map(|row| match row {
            Row::Heading {
                heading,
                folded,
                count,
            } => 2 + heading_text(*heading, *folded, *count).chars().count(),
            Row::Item(variant) => MARKS_WIDTH + (content.label_of)(*variant).chars().count(),
            Row::Gap => 0,
        })
        .max()
        .unwrap_or(0);
    u16::try_from(widest + 2).unwrap_or(u16::MAX)
}

pub(super) fn draw_heading(
    frame: &mut Frame,
    line: Rect,
    heading: Heading,
    folded: bool,
    count: usize,
    focused: bool,
    ctx: &ViewCtx<'_>,
) {
    let style = if focused {
        ctx.theme.focus()
    } else {
        ctx.theme
            .style(Token::Accent, Token::Background)
            .add_modifier(Modifier::BOLD)
    };
    let text = format!(
        "{} {}",
        marker(ctx, focused),
        heading_text(heading, folded, count)
    );
    frame.render_widget(Paragraph::new(Line::styled(text, style)), line);
}

pub(super) fn draw_item(
    frame: &mut Frame,
    line: Rect,
    variant: Variant,
    focused: bool,
    content: &Content<'_>,
    ctx: &ViewCtx<'_>,
) {
    let style = if focused {
        ctx.theme.focus()
    } else {
        ctx.theme.base()
    };
    let favourite = if content.favourites.contains(&variant) {
        ctx.glyphs.favourite
    } else {
        ctx.glyphs.not_favourite
    };
    let star = if family_ui(variant.family()).popular {
        ctx.glyphs.star
    } else {
        " "
    };
    let text = format!(
        "{} {favourite} {star} {}",
        marker(ctx, focused),
        (content.label_of)(variant)
    );
    frame.render_widget(Paragraph::new(Line::styled(text, style)), line);
}
