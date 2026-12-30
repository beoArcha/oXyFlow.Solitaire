//! The two switches under the variants list and the hints that explain them. Each switch shows both
//! answers; the chosen one is bracketed, so the state reads by shape in both glyph modes too.

use oxysol_core::solver::has_model;
use oxysol_core::{GameOptions, Variant};
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::action::GameSelectCommand;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::mouse::contains;
use crate::settings::{Settings, VALUE_OFF_KEY, VALUE_ON_KEY};
use crate::solver::solver_covers;
use crate::text::columns_of as width_of;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::keys::keyed;
use crate::widgets::focus::marker;
use crate::widgets::menu_list::Highlight;

use super::{Focus, GameSelect};
use crate::effect::Effect;

/// The click cells of one switch: the label (which flips the value), the On answer and the
/// Off answer.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct SwitchHits {
    pub(super) label: Rect,
    pub(super) on: Rect,
    pub(super) off: Rect,
}

impl SwitchHits {
    /// What a press on this switch asks for: On gives `true`, Off gives `false`, the label gives
    /// the opposite of `now_on`, and anything else (or nothing drawn) gives `None`.
    pub(super) fn pressed(&self, cell: (u16, u16), now_on: bool) -> Option<bool> {
        if contains(self.on, cell) {
            Some(true)
        } else if contains(self.off, cell) {
            Some(false)
        } else if contains(self.label, cell) {
            Some(!now_on)
        } else {
            None
        }
    }
}

/// One switch to draw: its label key, the command whose key it names, its value and its focus.
pub(super) struct Switch {
    label_key: &'static str,
    command: GameSelectCommand,
    on: bool,
    highlight: Highlight,
    /// Whether its key is text for the open search field.
    typing: bool,
}

impl Switch {
    /// The key and the name, or the name alone while the key does nothing, with the blank columns
    /// before it that keep the switch in its place.
    fn label(&self, ctx: &ViewCtx<'_>) -> (u16, String) {
        let name = t(self.label_key).into_owned();
        let whole = keyed(self.command, &name);
        if !self.typing && !ctx.keys_covered {
            return (0, whole);
        }
        (width_of(&whole).saturating_sub(width_of(&name)), name)
    }
}

fn draw_switch(frame: &mut Frame, area: Rect, switch: Switch, ctx: &ViewCtx<'_>) -> SwitchHits {
    let marker = marker(ctx, switch.highlight != Highlight::Off);
    let (blank, label) = switch.label(ctx);
    let lead = format!("{marker} {}", " ".repeat(usize::from(blank)));
    let head = format!("{lead}{label}  ");
    let on_word = t(VALUE_ON_KEY).into_owned();
    let off_word = t(VALUE_OFF_KEY).into_owned();
    let on_text = if switch.on {
        format!("[{on_word}]")
    } else {
        format!(" {on_word} ")
    };
    let off_text = if switch.on {
        format!(" {off_word} ")
    } else {
        format!("[{off_word}]")
    };
    let gap = "  ";
    let style = match switch.highlight {
        Highlight::Focused => ctx.theme.focus(),
        Highlight::Muted => ctx.theme.style(Token::TextMuted, Token::Background),
        Highlight::Off => ctx.theme.base(),
    };
    let parts = [head.as_str(), on_text.as_str(), gap, off_text.as_str()];
    let line = Line::from(
        parts
            .iter()
            .map(|text| Span::styled(*text, style))
            .collect::<Vec<_>>(),
    );
    let total: u16 = parts
        .iter()
        .fold(0u16, |sum, text| sum.saturating_add(width_of(text)));
    let x = area.x.saturating_add(area.width.saturating_sub(total) / 2);
    frame.render_widget(
        Paragraph::new(line),
        Rect::new(x, area.y, total, 1).intersection(area),
    );
    let lead_w = width_of(&lead);
    let head_w = width_of(&head);
    let on_w = width_of(&on_text);
    let off_w = width_of(&off_text);
    let cell = |start: u16, width: u16| Rect::new(start, area.y, width, 1).intersection(area);
    SwitchHits {
        label: cell(x.saturating_add(lead_w), head_w.saturating_sub(lead_w)),
        on: cell(x.saturating_add(head_w), on_w),
        off: cell(
            x.saturating_add(head_w)
                .saturating_add(on_w)
                .saturating_add(width_of(gap)),
            off_w,
        ),
    }
}

pub(super) fn draw_undo(
    frame: &mut Frame,
    area: Rect,
    highlight: Highlight,
    typing: bool,
    ctx: &ViewCtx<'_>,
) -> SwitchHits {
    draw_switch(
        frame,
        area,
        Switch {
            label_key: "menu.undo_label",
            command: GameSelectCommand::ToggleUndo,
            on: ctx.settings.undo_allowed,
            highlight,
            typing,
        },
        ctx,
    )
}

pub(super) fn draw_winnable(
    frame: &mut Frame,
    area: Rect,
    highlight: Highlight,
    typing: bool,
    ctx: &ViewCtx<'_>,
) -> SwitchHits {
    draw_switch(
        frame,
        area,
        Switch {
            label_key: "settings.row.winnable_only",
            command: GameSelectCommand::ToggleWinnable,
            on: ctx.settings.winnable_only,
            highlight,
            typing,
        },
        ctx,
    )
}

/// The hint under the winnable toggle, of the focused game.
fn winnable_hint(on: bool, focused: Option<Variant>, options: GameOptions) -> String {
    let key = match (on, focused) {
        (false, _) => "menu.winnable.off_hint",
        (true, None) => "menu.winnable.on_hint",
        (true, Some(variant)) if solver_covers(variant, options) => "menu.winnable.on_hint",
        (true, Some(variant)) if has_model(variant) => "menu.winnable.options_hint",
        (true, Some(_)) => "menu.winnable.no_search_hint",
    };
    t(key).into_owned()
}

/// Draws the line under each switch that has an `area` for it. The one of the undo switch names its key,
/// so it has none while that key is text or a window has the keys.
pub(super) fn draw_hints(
    frame: &mut Frame,
    undo_area: Option<Rect>,
    winnable_area: Option<Rect>,
    focused: Option<Variant>,
    ctx: &ViewCtx<'_>,
) {
    let muted = ctx.theme.style(Token::TextMuted, Token::Background);
    if let Some(area) = undo_area {
        let key = primary_key(GameSelectCommand::ToggleUndo).unwrap_or_default();
        let undo = tf("common.select.undo_hint", &[("key", &key)]);
        draw_centered(frame, area, undo, muted);
    }
    if let Some(area) = winnable_area {
        draw_centered(
            frame,
            area,
            winnable_hint(
                ctx.settings.winnable_only,
                focused,
                ctx.settings.game_options,
            ),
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
