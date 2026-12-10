//! The two toggles under the variants list and the hints that explain them.

use oxysol_core::GameOptions;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::action::GameSelectCommand;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::screens::ViewCtx;
use crate::screens::focus::{button_style, marker};
use crate::settings::Settings;
use crate::theme::Token;

use super::{Effect, Focus, GameSelect};

fn state_text(on: bool) -> String {
    if on {
        t("common.select.on").into_owned()
    } else {
        t("common.select.off").into_owned()
    }
}

/// Draws one toggle centered in `area` and returns the cells that answer a click.
fn draw_toggle(
    frame: &mut Frame,
    area: Rect,
    text: String,
    focused: bool,
    ctx: &ViewCtx<'_>,
) -> Rect {
    let text = format!("{} {text}", marker(ctx, focused));
    let width = u16::try_from(text.chars().count()).unwrap_or(u16::MAX);
    let x = area.x + area.width.saturating_sub(width) / 2;
    frame.render_widget(
        Paragraph::new(Line::styled(text, button_style(ctx, focused))).alignment(Alignment::Center),
        area,
    );
    Rect::new(x, area.y, width, 1).intersection(area)
}

pub(super) fn draw_undo(frame: &mut Frame, area: Rect, focused: bool, ctx: &ViewCtx<'_>) -> Rect {
    let state = state_text(ctx.settings.undo_allowed);
    let label = tf("common.select.undo", &[("state", &state)]);
    draw_toggle(frame, area, label, focused, ctx)
}

pub(super) fn draw_winnable(
    frame: &mut Frame,
    area: Rect,
    focused: bool,
    ctx: &ViewCtx<'_>,
) -> Rect {
    let state = state_text(ctx.settings.winnable_only);
    let key = primary_key(GameSelectCommand::ToggleWinnable).unwrap_or_default();
    let label = tf("menu.winnable.button", &[("key", &key), ("state", &state)]);
    draw_toggle(frame, area, label, focused, ctx)
}

/// The hint under the winnable toggle. With a rule option changed in the settings, the hint says
/// that those games deal any deal: the solver models the default rules only (T-53).
fn winnable_hint(on: bool, options: GameOptions) -> String {
    let key = match (on, options.is_default()) {
        (false, _) => "menu.winnable.off_hint",
        (true, true) => "menu.winnable.on_hint",
        (true, false) => "menu.winnable.options_hint",
    };
    t(key).into_owned()
}

pub(super) fn draw_hints(
    frame: &mut Frame,
    undo_area: Rect,
    winnable_area: Option<Rect>,
    ctx: &ViewCtx<'_>,
) {
    let key = primary_key(GameSelectCommand::ToggleUndo).unwrap_or_default();
    let muted = ctx.theme.style(Token::TextMuted, Token::Background);
    let undo = tf("common.select.undo_hint", &[("key", &key)]);
    draw_centered(frame, undo_area, undo, muted);
    if let Some(area) = winnable_area {
        draw_centered(
            frame,
            area,
            winnable_hint(ctx.settings.winnable_only, ctx.settings.game_options),
            muted,
        );
    }
}

fn draw_centered(frame: &mut Frame, area: Rect, text: String, style: Style) {
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
        area,
    );
}

impl GameSelect {
    pub(super) fn toggle_undo(ctx: &ViewCtx<'_>) -> Effect {
        Effect::Apply(Settings {
            undo_allowed: !ctx.settings.undo_allowed,
            ..ctx.settings.clone()
        })
    }

    pub(super) fn toggle_winnable(ctx: &ViewCtx<'_>) -> Effect {
        Effect::Apply(Settings {
            winnable_only: !ctx.settings.winnable_only,
            ..ctx.settings.clone()
        })
    }

    pub(super) fn press_toggle(&self, ctx: &ViewCtx<'_>) -> Effect {
        match self.focus {
            Focus::Winnable => Self::toggle_winnable(ctx),
            Focus::Undo | Focus::List => Self::toggle_undo(ctx),
        }
    }
}
