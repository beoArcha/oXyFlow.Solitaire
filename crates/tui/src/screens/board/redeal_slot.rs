//! Drawing of the clickable redeal slot shown in the top row of horizontal fan layouts.

use oxysol_core::{MerciState, RedealStatus};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Block, BorderType, Widget};

use crate::action::BoardCommand;
use crate::i18n::t;
use crate::input::primary_key;
use crate::screens::ViewCtx;
use crate::theme::Token;
use crate::widgets::guide::ASCII_BORDER;

/// Draws the redeal button slot inside `rect`, showing the key hint, remaining redeals, and an
/// optional merci badge when a free buried-card extract is ready.
pub(super) fn draw(buf: &mut Buffer, rect: Rect, status: RedealStatus, ctx: &ViewCtx<'_>) {
    let active = status.redeals_left > 0;
    let style = if active {
        ctx.theme.style(Token::Accent, Token::Surface)
    } else {
        ctx.theme.style(Token::Slot, Token::Table)
    };
    let mut block = Block::bordered().border_style(style).style(style);
    if ctx.glyphs.unicode {
        block = block.border_type(if active {
            BorderType::Double
        } else {
            BorderType::Plain
        });
    } else {
        block = block.border_set(ASCII_BORDER);
    }
    block.render(rect, buf);
    let key = primary_key(BoardCommand::Redeal).unwrap_or_default();
    if rect.width >= 4 && rect.height >= 2 {
        let key_w = u16::try_from(key.chars().count()).unwrap_or(0);
        let key_x = rect.x + rect.width.saturating_sub(key_w) / 2;
        buf.set_string(key_x.max(rect.x + 1), rect.y, &key, style);
    }
    let mark = if active {
        ctx.glyphs.recycle
    } else {
        ctx.glyphs.spent
    };
    let text = format!("{mark} {}", status.redeals_left);
    let width = u16::try_from(text.chars().count()).unwrap_or(0);
    let tx = rect.x + rect.width.saturating_sub(width) / 2;
    let ty = rect.y + rect.height / 2;
    if ty > rect.y && ty + 1 < rect.bottom() {
        buf.set_string(tx.max(rect.x + 1), ty, &text, style);
    }
    if status.merci == Some(MerciState::Available) && rect.height >= 3 && rect.width >= 5 {
        let badge = t("board.redeal.merci_badge");
        let bw = u16::try_from(badge.chars().count()).unwrap_or(0);
        let bx = rect.x + rect.width.saturating_sub(bw) / 2;
        buf.set_string(bx.max(rect.x + 1), rect.bottom() - 1, badge.as_ref(), style);
    }
}
