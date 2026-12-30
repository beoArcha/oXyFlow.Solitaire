use oxysol_core::Variant;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::super::rows::{Row, heading_text};
use super::Content;
use crate::game_ui::family_ui;
use crate::text::width as text_width;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::focus::marker;
use crate::widgets::menu_list::Highlight;

/// Columns of the focus marker and the space after it.
const MARKER_COLUMNS: usize = 2;
/// Focus marker, space, favourite, space, popular star, space, waiting mark, space.
const MARKS_WIDTH: usize = 8;
pub(super) const MARKS_OFFSET: u16 = MARKER_COLUMNS as u16;
pub(super) const MARKS_CELLS: u16 = 3;
/// Columns past the widest row: a gap and the scroll bar.
const BAR_RESERVE_COLUMNS: usize = 2;

pub(super) fn block_width(content: &Content<'_>) -> u16 {
    let widest = content
        .rows
        .iter()
        .map(|row| match row {
            Row::Heading {
                heading,
                folded,
                count,
            } => MARKER_COLUMNS + text_width(&heading_text(*heading, *folded, *count)),
            Row::Item(variant) => MARKS_WIDTH + text_width(&(content.label_of)(*variant)),
            Row::Gap => 0,
        })
        .max()
        .unwrap_or(0);
    u16::try_from(widest + BAR_RESERVE_COLUMNS).unwrap_or(u16::MAX)
}

fn filled(text: String, width: u16, style: ratatui::style::Style) -> Line<'static> {
    let filler = " ".repeat(usize::from(width).saturating_sub(text_width(&text)));
    Line::from(vec![Span::styled(text, style), Span::styled(filler, style)])
}

pub(super) fn draw_heading(
    frame: &mut Frame,
    line: Rect,
    row: &Row,
    highlight: Highlight,
    is_focus: bool,
    ctx: &ViewCtx<'_>,
) {
    let Row::Heading {
        heading,
        folded,
        count,
    } = row
    else {
        return;
    };
    let style = match (highlight, is_focus) {
        (Highlight::Focused, true) => ctx.theme.focus(),
        (Highlight::Muted, true) => ctx.theme.style(Token::TextMuted, Token::Background),
        (Highlight::Focused, false) | (Highlight::Muted, false) | (Highlight::Off, _) => ctx
            .theme
            .style(Token::Accent, Token::Background)
            .add_modifier(Modifier::BOLD),
    };
    let text = format!(
        "{} {}",
        marker(ctx, is_focus && highlight != Highlight::Off),
        heading_text(*heading, *folded, *count)
    );
    frame.render_widget(Paragraph::new(filled(text, line.width, style)), line);
}

pub(super) fn draw_item(
    frame: &mut Frame,
    line: Rect,
    variant: Variant,
    highlight: Highlight,
    is_focus: bool,
    content: &Content<'_>,
    ctx: &ViewCtx<'_>,
) {
    let style = match (highlight, is_focus) {
        (Highlight::Focused, true) => ctx.theme.focus(),
        (Highlight::Muted, true) => ctx.theme.style(Token::TextMuted, Token::Background),
        (Highlight::Focused, false) | (Highlight::Muted, false) | (Highlight::Off, _) => {
            ctx.theme.base()
        }
    };
    let focused = is_focus && highlight != Highlight::Off;
    let favourite = if content.favourites.contains(&variant) {
        ctx.glyphs.favourite
    } else {
        " "
    };
    let star = if family_ui(variant.family()).popular {
        ctx.glyphs.star
    } else {
        " "
    };
    let saved = if content.waiting.contains(&variant) {
        ctx.glyphs.saved
    } else {
        " "
    };
    let text = format!(
        "{} {favourite} {star} {saved} {}",
        marker(ctx, focused),
        (content.label_of)(variant)
    );
    frame.render_widget(Paragraph::new(filled(text, line.width, style)), line);
}
