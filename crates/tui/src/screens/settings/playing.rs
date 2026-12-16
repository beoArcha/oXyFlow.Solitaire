//! The line under the Sound list: the title and place of the piece the playing sample names.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::i18n::{t, tf};
use crate::screens::ViewCtx;
use crate::theme::Token;

pub(super) fn draw(frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
    let Some(piece) = ctx.playing_sample.and_then(|playing| playing.piece) else {
        return;
    };
    let group = t(piece.group_key);
    let index = piece.index.to_string();
    let count = piece.count.to_string();
    let text = tf(
        "settings.audio.playing",
        &[
            ("title", &piece.title),
            ("genre", &group),
            ("index", &index),
            ("count", &count),
        ],
    );
    let style = ctx.theme.style(Token::TextMuted, Token::Background);
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
        area,
    );
}
