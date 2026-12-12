//! The two switches under the variants list and the hints that explain them. Each switch shows both
//! answers; the chosen one is bracketed, so the state reads by shape in both glyph modes too.

use oxysol_core::GameOptions;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::action::GameSelectCommand;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::mouse::contains;
use crate::screens::ViewCtx;
use crate::screens::focus::{button_style, marker};
use crate::settings::Settings;
use crate::theme::Token;

use super::{Effect, Focus, GameSelect};

/// The click cells of one switch: the label (which toggles), the On answer and the Off answer.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct SwitchHits {
    label: Rect,
    on: Rect,
    off: Rect,
}

impl SwitchHits {
    /// The answer under `cell`: `Some(true)` for On, `Some(false)` for Off, `None` on the label.
    pub(super) fn answer_at(&self, cell: (u16, u16)) -> Option<bool> {
        if contains(self.on, cell) {
            Some(true)
        } else if contains(self.off, cell) {
            Some(false)
        } else {
            None
        }
    }

    pub(super) fn label_at(&self, cell: (u16, u16)) -> bool {
        contains(self.label, cell)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Label,
    On,
    Off,
    Gap,
}

fn width_of(text: &str) -> u16 {
    u16::try_from(text.chars().count()).unwrap_or(u16::MAX)
}

/// The template `menu.switch_line` split at its placeholders, each piece tagged with the part of
/// the switch it belongs to, so the click cells are measured from the same parts that draw the line.
fn switch_parts(
    template: &str,
    label: &str,
    key: &str,
    on: &str,
    off: &str,
) -> Vec<(Part, String)> {
    let mut parts: Vec<(Part, String)> = vec![(Part::Label, String::new())];
    let mut rest = template;
    loop {
        let Some(open) = rest.find('{') else {
            if let Some((_, text)) = parts.last_mut() {
                text.push_str(rest);
            }
            break;
        };
        let (before, tail) = rest.split_at(open);
        if !before.is_empty() {
            let part = match parts.last().map(|(part, _)| *part) {
                Some(Part::On) => Part::Gap,
                Some(Part::Label) | Some(Part::Off) | Some(Part::Gap) | None => Part::Label,
            };
            if part == Part::Gap {
                parts.push((Part::Gap, before.to_owned()));
            } else if let Some((_, text)) = parts.last_mut() {
                text.push_str(before);
            }
        }
        let Some(close) = tail.find('}') else {
            if let Some((_, text)) = parts.last_mut() {
                text.push_str(tail);
            }
            break;
        };
        let name = &tail[1..close];
        let (part, text) = match name {
            "label" => (Part::Label, label),
            "key" => (Part::Label, key),
            "on" => (Part::On, on),
            "off" => (Part::Off, off),
            _ => (Part::Label, &tail[..=close]),
        };
        parts.push((part, text.to_owned()));
        rest = &tail[close + 1..];
    }
    parts.retain(|(_, text)| !text.is_empty());
    parts
}

fn draw_switch(
    frame: &mut Frame,
    area: Rect,
    label: &str,
    key: &str,
    chosen_on: bool,
    focused: bool,
    ctx: &ViewCtx<'_>,
) -> SwitchHits {
    let on_word = t("settings.value.on").into_owned();
    let off_word = t("settings.value.off").into_owned();
    let on_text = if chosen_on {
        format!("[{on_word}]")
    } else {
        format!(" {on_word} ")
    };
    let off_text = if chosen_on {
        format!(" {off_word} ")
    } else {
        format!("[{off_word}]")
    };
    let template = t("menu.switch_line").into_owned();
    let mut parts = vec![(Part::Label, format!("{} ", marker(ctx, focused)))];
    parts.extend(switch_parts(&template, label, key, &on_text, &off_text));
    let style: Style = button_style(ctx, focused);
    let line = Line::from(
        parts
            .iter()
            .map(|(_, text)| Span::styled(text.clone(), style))
            .collect::<Vec<_>>(),
    );
    let total: u16 = parts
        .iter()
        .fold(0u16, |sum, (_, text)| sum.saturating_add(width_of(text)));
    let x = area.x.saturating_add(area.width.saturating_sub(total) / 2);
    let y = area.y;
    frame.render_widget(
        Paragraph::new(line),
        Rect::new(x, y, total, 1).intersection(area),
    );
    let mut hits = SwitchHits::default();
    let mut cursor = x;
    let mut label_start: Option<u16> = None;
    for (part, text) in &parts {
        let width = width_of(text);
        let rect = Rect::new(cursor, y, width, 1).intersection(area);
        match part {
            Part::Label => {
                let start = *label_start.get_or_insert(cursor);
                hits.label = Rect::new(
                    start,
                    y,
                    cursor.saturating_add(width).saturating_sub(start),
                    1,
                )
                .intersection(area);
            }
            Part::On => hits.on = rect,
            Part::Off => hits.off = rect,
            Part::Gap => {}
        }
        cursor = cursor.saturating_add(width);
    }
    if hits.on.width > 0 {
        hits.label.width = hits.label.width.min(hits.on.x.saturating_sub(hits.label.x));
    }
    hits
}

pub(super) fn draw_undo(
    frame: &mut Frame,
    area: Rect,
    focused: bool,
    ctx: &ViewCtx<'_>,
) -> SwitchHits {
    let key = primary_key(GameSelectCommand::ToggleUndo).unwrap_or_default();
    draw_switch(
        frame,
        area,
        &t("menu.undo_label"),
        &key,
        ctx.settings.undo_allowed,
        focused,
        ctx,
    )
}

pub(super) fn draw_winnable(
    frame: &mut Frame,
    area: Rect,
    focused: bool,
    ctx: &ViewCtx<'_>,
) -> SwitchHits {
    let key = primary_key(GameSelectCommand::ToggleWinnable).unwrap_or_default();
    draw_switch(
        frame,
        area,
        &t("settings.row.winnable_only"),
        &key,
        ctx.settings.winnable_only,
        focused,
        ctx,
    )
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
        Paragraph::new(Line::styled(text, style)).alignment(ratatui::layout::Alignment::Center),
        area,
    );
}

impl GameSelect {
    pub(super) fn set_undo(ctx: &ViewCtx<'_>, on: bool) -> Effect {
        if ctx.settings.undo_allowed == on {
            Effect::None
        } else {
            Effect::Apply(Settings {
                undo_allowed: on,
                ..ctx.settings.clone()
            })
        }
    }

    pub(super) fn set_winnable(ctx: &ViewCtx<'_>, on: bool) -> Effect {
        if ctx.settings.winnable_only == on {
            Effect::None
        } else {
            Effect::Apply(Settings {
                winnable_only: on,
                ..ctx.settings.clone()
            })
        }
    }

    pub(super) fn toggle_undo(ctx: &ViewCtx<'_>) -> Effect {
        Self::set_undo(ctx, !ctx.settings.undo_allowed)
    }

    pub(super) fn toggle_winnable(ctx: &ViewCtx<'_>) -> Effect {
        Self::set_winnable(ctx, !ctx.settings.winnable_only)
    }

    pub(super) fn press_toggle(&self, ctx: &ViewCtx<'_>) -> Effect {
        match self.focus {
            Focus::Winnable => Self::toggle_winnable(ctx),
            Focus::Undo | Focus::List => Self::toggle_undo(ctx),
        }
    }
}
