//! One flag in a frame of the surrounding text style, or on a ground of its own in the list. Both
//! keep the white and black parts of a flag apart from the ground around them.

use ratatui::style::Style;
use ratatui::text::Span;

use super::flag_spans;
use crate::i18n::Locale;
use crate::theme::{ThemeId, Token};
use crate::view::ViewCtx;

/// Width of a framed flag in cells: one edge cell, the four flag columns and one edge cell.
pub(super) const FLAG_BOX_WIDTH: u16 = 6;
/// The cell left and right of a flag in the list ground.
pub(super) const GROUND_CELL: &str = "█";

const TOP_EDGE: &str = "┌────┐";
const BOTTOM_EDGE: &str = "└────┘";

pub(super) fn top_edge(style: Style) -> Span<'static> {
    Span::styled(TOP_EDGE, style)
}

pub(super) fn bottom_edge(style: Style) -> Span<'static> {
    Span::styled(BOTTOM_EDGE, style)
}

/// The token of the ground beside a flag in the list: a mid tone that stands apart from both
/// white and black pixels in every theme, including High Contrast.
pub(super) fn ground_token(ctx: &ViewCtx<'_>) -> Token {
    if ctx.theme.id() == ThemeId::HighContrast {
        Token::CardBack
    } else {
        Token::Border
    }
}

pub(super) fn ground_span(ctx: &ViewCtx<'_>) -> Span<'static> {
    let token = ground_token(ctx);
    Span::styled(GROUND_CELL, ctx.theme.style(token, token))
}

/// One framed row of a flag: the edge, two pixel rows and the edge. `half` is 0 for the top
/// row of the flag and 1 for its bottom row.
pub(super) fn flag_row(
    locale: Locale,
    half: usize,
    ctx: &ViewCtx<'_>,
    style: Style,
) -> Vec<Span<'static>> {
    let mut row = vec![Span::styled("│", style)];
    row.extend(flag_spans(locale, half, ctx));
    row.push(Span::styled("│", style));
    row
}
