//! Drawing of the clickable close-gaps button shown below the stock in 5x5 grid layouts.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::widgets::{Block, BorderType, Widget};

use crate::action::BoardCommand;
use crate::i18n::t;
use crate::input::primary_key;
use crate::screens::ViewCtx;
use crate::text::{clip, columns_of};
use crate::theme::Token;
use crate::widgets::guide::ASCII_BORDER;

/// Localization key of the close-gaps button label, shared with the possible moves panel.
pub(crate) const LABEL_KEY: &str = "board.moves.label.close_gaps";

/// Draws the close-gaps button inside `rect`. Active, hinted and inactive states differ by both
/// border shape and key brackets (`[s]` vs `(s)`), so the state is legible without color.
pub(super) fn draw(buf: &mut Buffer, rect: Rect, active: bool, hinted: bool, ctx: &ViewCtx<'_>) {
    let (mut style, mut border) = if hinted {
        let raised = ctx.theme.style(Token::Hint, Token::Surface);
        (raised, raised)
    } else if active {
        let raised = ctx.theme.style(Token::Accent, Token::Surface);
        (raised, raised)
    } else {
        (
            ctx.theme.style(Token::TableText, Token::Table),
            ctx.theme.style(Token::Slot, Token::Table),
        )
    };
    if ctx.settings.low_vision && (active || hinted) {
        style = style.add_modifier(Modifier::BOLD);
        border = border.add_modifier(Modifier::BOLD);
    }
    let mut block = Block::bordered().border_style(border).style(style);
    if ctx.glyphs.unicode {
        block = block.border_type(if active || hinted {
            BorderType::Double
        } else {
            BorderType::Plain
        });
    } else {
        block = block.border_set(ASCII_BORDER);
    }
    block.render(rect, buf);
    let inner_max = usize::from(rect.width.saturating_sub(2));
    if inner_max == 0 || rect.height < 2 {
        return;
    }
    let key = primary_key(BoardCommand::Stock).unwrap_or_default();
    let badge = if hinted {
        format!(" [{key}] {} ", ctx.glyphs.hint_source)
    } else if active {
        format!(" [{key}] ")
    } else {
        format!(" ({key}) ")
    };
    let badge_text = clip(&badge, inner_max);
    let badge_w = columns_of(&badge_text);
    let badge_x = rect.x + rect.width.saturating_sub(badge_w) / 2;
    buf.set_stringn(
        badge_x.max(rect.x + 1),
        rect.y,
        &badge_text,
        inner_max,
        border,
    );
    let ty = rect.y + rect.height / 2;
    if ty > rect.y && ty + 1 < rect.bottom() {
        let label = clip(&t(LABEL_KEY), inner_max);
        let label_w = columns_of(&label);
        let tx = rect.x + rect.width.saturating_sub(label_w) / 2;
        buf.set_stringn(tx.max(rect.x + 1), ty, &label, inner_max, style);
    }
}
