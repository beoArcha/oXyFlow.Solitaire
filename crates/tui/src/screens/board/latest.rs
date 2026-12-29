//! The latest earned achievement on the board: at the right end of the header row (Compact), in
//! the space the facts leave there, and on the heading row of the `Game` compartment (Standard
//! and Wide), between its heading and the new game button. Shown whole or not at all; it never
//! moves, shortens or wraps a fact, so it is the first thing dropped when there is no room. While
//! a notice stands in the message at the bottom the corner waits, so the achievement is shown
//! once.

use ratatui::Frame;
use ratatui::layout::Rect;

use super::header::RIGHT_EDGE_MARGIN;
use crate::i18n::t;
use crate::screens::ViewCtx;
use crate::text::columns_of;
use crate::theme::Token;
use crate::widgets::guide;

fn corner_ready(ctx: &ViewCtx<'_>) -> bool {
    ctx.notice.is_none()
}

/// The corner on the header row: right aligned in the columns from `shown_end` (one past the
/// last fact) to one cell before the right end of `header`, which stays free like the facts'.
pub(super) fn on_header(frame: &mut Frame, header: Rect, shown_end: u16, ctx: &ViewCtx<'_>) {
    if !corner_ready(ctx) {
        return;
    }
    let right = header.right().saturating_sub(RIGHT_EDGE_MARGIN);
    let from = shown_end.saturating_add(1);
    if from >= right {
        return;
    }
    crate::screens::latest::draw_right(
        frame,
        Rect::new(from, header.y, right - from, 1),
        ctx.theme.style(Token::Success, Token::Background),
        ctx,
    );
}

/// The corner on the heading row of the `Game` compartment of the panel `panel`: between the
/// heading and the new game button (or the right edge of the text when there is no button).
pub(super) fn on_game_box(frame: &mut Frame, panel: Rect, ctx: &ViewCtx<'_>) {
    if !corner_ready(ctx) {
        return;
    }
    let text = guide::game_text(panel);
    if text.width == 0 || text.y == panel.y {
        return;
    }
    let heading = columns_of(&t("board.guide.game_title"));
    let left = text.x.saturating_add(heading).saturating_add(1);
    let right =
        guide::new_game::button(panel).map_or(text.right(), |button| button.x.saturating_sub(1));
    if right <= left {
        return;
    }
    crate::screens::latest::draw_right(
        frame,
        Rect::new(left, text.y - 1, right - left, 1),
        ctx.theme.style(Token::Success, Token::Surface),
        ctx,
    );
}
