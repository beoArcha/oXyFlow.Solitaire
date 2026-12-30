//! The search field and the legend of the game menu. The field is a button while closed (its key or a
//! click opens it) and shows what was typed with a cursor while open. Both forms are text, so the
//! state is visible without color.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::action::GameSelectCommand;
use crate::i18n::{t, tf};
use crate::text::columns_of;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::Ground;
use crate::widgets::controls::button::{self, Button, centred_in};
use crate::widgets::controls::keys::labelled;

use super::{Focus, GameSelect};

const CURSOR: &str = "_";

/// Draws the field centered in `area`; `text` is `None` while the field is closed, and `typing` says
/// whether characters go into it. Returns the cells that open the field on a click.
pub(super) fn draw_field(
    frame: &mut Frame,
    area: Rect,
    text: Option<&str>,
    typing: bool,
    ctx: &ViewCtx<'_>,
) -> Rect {
    let label = t("menu.search.label");
    let Some(typed) = text else {
        let button = Button::with_key(GameSelectCommand::Search, label);
        let rect = centred_in(area, button.width());
        button.draw(frame, rect, button::Focus::Elsewhere, Ground::Screen, ctx);
        return rect;
    };
    let cursor = if typing { CURSOR } else { " " };
    let field = format!("[ {} ]", labelled(&label, &format!("{typed}{cursor}")));
    let style = if typing && !ctx.keys_covered {
        ctx.theme.focus()
    } else {
        ctx.theme.base()
    };
    let rect = centred_in(area, columns_of(&field));
    frame.render_widget(Paragraph::new(Line::styled(field, style)), rect);
    rect
}

/// Draws the legend of the three marks.
pub(super) fn draw_legend(frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
    let text = tf(
        "menu.legend",
        &[
            ("star", ctx.glyphs.star),
            ("favourite", ctx.glyphs.favourite),
            ("saved", ctx.glyphs.saved),
        ],
    );
    let muted = ctx.theme.style(Token::TextMuted, Token::Background);
    frame.render_widget(
        Paragraph::new(Line::styled(text, muted)).alignment(Alignment::Center),
        area,
    );
}

/// Draws the message that no game matches `text`.
pub(super) fn draw_no_match(frame: &mut Frame, area: Rect, text: &str, ctx: &ViewCtx<'_>) {
    let message = tf("menu.no_match", &[("text", text)]);
    let muted = ctx.theme.style(Token::TextMuted, Token::Background);
    frame.render_widget(
        Paragraph::new(Line::styled(message, muted)).alignment(Alignment::Center),
        area,
    );
}

impl GameSelect {
    pub(super) fn query(&self) -> &str {
        self.search.as_deref().unwrap_or("")
    }

    pub(super) fn filtering(&self) -> bool {
        !self.query().trim().is_empty()
    }

    pub(super) fn open_search(&mut self) {
        self.search.get_or_insert_with(String::new);
        self.focus = Focus::List;
    }

    pub(super) fn close_search(&mut self, ctx: &ViewCtx<'_>) {
        let open_rows = self.rows(ctx);
        let focused = self.list.focused_item(&open_rows, &ctx.settings.favourites);
        self.search = None;
        if let Some(item) = focused {
            self.list.set_focus_item(item);
        }
        let restored_rows = self.rows(ctx);
        self.list
            .keep_resolved_in_view(&restored_rows, &ctx.settings.favourites);
    }

    pub(super) fn type_key(&mut self, key: &KeyEvent) -> bool {
        let Some(text) = self.search.as_mut() else {
            return false;
        };
        match key.code {
            KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => text.push(c),
            KeyCode::Backspace => {
                text.pop();
            }
            _ => return false,
        }
        self.list.reset();
        true
    }
}
