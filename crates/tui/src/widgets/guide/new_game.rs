//! The new game button of the `Game` compartment of the guide panel: a button on the heading
//! row, right aligned, that a click or `n` runs. The panel is drawn only at the Standard size
//! and above, so the button is too; the mouse meets it at the rectangle [`button`] gives, the
//! same one it is drawn in.

use ratatui::layout::Rect;

use super::{FRAME_ROWS, GAME_TITLE_KEY, SIDE};
use crate::action::BoardCommand;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::widgets::text::columns_of;

pub fn text() -> String {
    let key = primary_key(BoardCommand::NewGame).unwrap_or_default();
    let label = t("board.guide.new_game");
    tf(
        "board.guide.new_game_button",
        &[("key", &key), ("label", &label)],
    )
}

/// The rectangle of the new game button of the `Game` compartment of the panel `area`: right
/// aligned on the heading row, as wide as its text. `None` when the panel has no room for it beside
/// the heading.
pub fn button(area: Rect) -> Option<Rect> {
    if area.width <= 2 * SIDE || area.height <= FRAME_ROWS {
        return None;
    }
    let inner = area.width - 2 * SIDE;
    let width = columns_of(&text());
    let heading = columns_of(&t(GAME_TITLE_KEY));
    if heading.saturating_add(width).saturating_add(1) > inner {
        return None;
    }
    Some(Rect::new(area.right() - SIDE - width, area.y + 1, width, 1))
}
