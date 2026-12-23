//! The line of keys above the buttons of the player window: what no label shows at the focused
//! place. The keys come from the key table and stay out of the line where they would do nothing.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::{Focus, PlayerButton, PlayerWindow};
use crate::action::Nav;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::screens::ViewCtx;
use crate::theme::Token;
use crate::widgets::text::width as text_width;

const HINT_KEY: &str = "settings.player.key_hint";
const GAP: &str = "   ";

struct Hint {
    keys: String,
    action: String,
}

fn hint(keys: impl Into<String>, action: String) -> Hint {
    Hint {
        keys: keys.into(),
        action,
    }
}

fn key(action: impl Into<crate::action::Action>) -> String {
    primary_key(action).unwrap_or_default()
}

fn text_of(hint: &Hint) -> String {
    tf(HINT_KEY, &[("keys", &hint.keys), ("action", &hint.action)])
}

fn button_word(state: &PlayerWindow, index: usize) -> Option<String> {
    match PlayerButton::ALL.get(index)? {
        PlayerButton::Previous => state
            .has_neighbour(false)
            .then(|| t("settings.player.previous").into_owned()),
        PlayerButton::Next => state
            .has_neighbour(true)
            .then(|| t("settings.player.next").into_owned()),
        PlayerButton::Toggle => {
            if state.playing.is_some() {
                Some(t("settings.footer.stop").into_owned())
            } else {
                state
                    .has_playable_chosen()
                    .then(|| t("settings.player.play").into_owned())
            }
        }
        PlayerButton::Close => Some(t("menu.footer.close").into_owned()),
    }
}

fn hints(state: &PlayerWindow) -> Vec<Hint> {
    let mut hints = vec![hint(
        key(Nav::FocusNext),
        t("settings.player.next_field").into_owned(),
    )];
    let enter = key(Nav::Select);
    match state.focus {
        Focus::List => {
            if state.has_playable_chosen() {
                hints.push(hint(enter, t("settings.player.play").into_owned()));
            }
        }
        Focus::Timbre => {
            if state.available {
                let arrows = format!("{}/{}", key(Nav::Left), key(Nav::Right));
                hints.push(hint(
                    format!("{arrows}/{enter}"),
                    t("settings.footer.change").into_owned(),
                ));
            }
        }
        Focus::Sound => {
            if state.available {
                let arrows = format!("{}/{}", key(Nav::Left), key(Nav::Right));
                hints.push(hint(arrows, t("settings.footer.change").into_owned()));
                hints.push(hint(enter, t("settings.footer.toggle").into_owned()));
            }
        }
        Focus::Button(index) => {
            if let Some(word) = button_word(state, index) {
                hints.push(hint(enter, word));
            }
        }
    }
    hints
}

/// Columns of the key line at the current locale.
pub(super) fn width(state: &PlayerWindow) -> usize {
    let hints = hints(state);
    let gap = text_width(GAP);
    let text: usize = hints.iter().map(|hint| text_width(&text_of(hint))).sum();
    text + gap * hints.len().saturating_sub(1)
}

pub(super) fn draw(frame: &mut Frame, area: Rect, state: &PlayerWindow, ctx: &ViewCtx<'_>) {
    let key_style = ctx.theme.style(Token::Accent, Token::Surface);
    let label_style = ctx.theme.style(Token::TextMuted, Token::Surface);
    let mut spans = Vec::new();
    for (index, hint) in hints(state).into_iter().enumerate() {
        if index > 0 {
            spans.push(Span::styled(GAP, label_style));
        }
        let rest = tf(HINT_KEY, &[("keys", ""), ("action", &hint.action)]);
        spans.push(Span::styled(hint.keys, key_style));
        spans.push(Span::styled(rest, label_style));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
        area,
    );
}
