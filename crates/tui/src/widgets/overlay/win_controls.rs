//! Rendering and input helpers for the win-screen sound controls and Skip button.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::dialog::{self, Button};
use super::win::{MUTE_ALWAYS, WIN_SLIDER};
use super::win_sound::{MUTE_BUTTON_GAP, WinState};
use crate::action::Action;
use crate::audio::ChannelSettings;
use crate::celebration::CelebrationId;
use crate::i18n::{t, tf};
use crate::input::{KeySpec, primary_key};
use crate::mouse::{self, contains};
use crate::screens::ViewCtx;
use crate::screens::settings::unavailable_reason_key;
use crate::theme::Token;
use crate::widgets::slider::TRACK_WIDTH;
use crate::widgets::sound_row::{self, KeyOutcome, RowOutcome};

pub(super) fn slider_text(win: &WinState, focused: bool, unicode: bool, width: u16) -> String {
    let active = win.sound_controls_active();
    let mark = marker_text(unicode, active && focused);
    let name = t("settings.row.win_enabled");
    let used = u16::try_from(name.chars().count() + 6).unwrap_or(u16::MAX);
    let track_width = sound_row::track_width_for(width.saturating_sub(used));
    let content = sound_row::value_text(win.win_channel, track_width, unicode, None);
    let shown = if active {
        content
    } else {
        format!("({content})")
    };
    format!("{mark} {name}  {shown}")
}

pub(super) fn slider_wanted_width() -> u16 {
    let name = t("settings.row.win_enabled");
    let sample = sound_row::value_text(ChannelSettings::default(), TRACK_WIDTH, true, None);
    u16::try_from(name.chars().count() + sample.chars().count() + 8).unwrap_or(u16::MAX)
}

fn marker_text(unicode: bool, focused: bool) -> &'static str {
    if !focused {
        " "
    } else if unicode {
        "►"
    } else {
        ">"
    }
}

pub(super) fn mute_now_label(win: &WinState) -> String {
    if win.can_mute_now() {
        tf("common.dialog.win_mute_now", &[("key", "x")])
    } else if win.sound_controls_active() && win.win_channel.enabled && win.muted_now {
        t("common.dialog.win_muted_now").into_owned()
    } else {
        t("common.dialog.win_mute_now_plain").into_owned()
    }
}

pub(super) fn mute_always_label(win: &WinState) -> String {
    let shift_x = KeySpec::ch('X').display();
    if !win.sound_controls_active() {
        t("common.dialog.win_mute_always_plain").into_owned()
    } else if win.win_channel.enabled {
        tf("common.dialog.win_mute_always", &[("key", &shift_x)])
    } else {
        tf("common.dialog.win_sound_on", &[("key", &shift_x)])
    }
}

pub(super) fn skip_label() -> String {
    let esc = primary_key(Action::Back).unwrap_or_default();
    tf("common.dialog.win_skip", &[("key", &esc)])
}

pub(super) fn mute_row_wanted_width(win: &WinState, marker_columns: u16) -> u16 {
    let left =
        u16::try_from(mute_now_label(win).chars().count()).unwrap_or(u16::MAX) + marker_columns;
    let right =
        u16::try_from(mute_always_label(win).chars().count()).unwrap_or(u16::MAX) + marker_columns;
    left.saturating_add(MUTE_BUTTON_GAP).saturating_add(right)
}

pub(super) fn reason_text(win: &WinState) -> Option<String> {
    if !win.audio_status.is_ready() {
        unavailable_reason_key(win.audio_status).map(|key| t(key).into_owned())
    } else if !win.sound_enabled {
        Some(t("common.dialog.win_sound_off").into_owned())
    } else {
        None
    }
}

pub(super) fn footer_text(
    celebration: CelebrationId,
    win: &WinState,
    focus: usize,
    unicode: bool,
) -> String {
    let mut parts = Vec::new();
    let tab = primary_key(Action::FocusNext).unwrap_or_default();
    let enter = primary_key(Action::Select).unwrap_or_default();
    let arrows = if unicode { "◄ ►" } else { "< >" };
    if focus == WIN_SLIDER && win.sound_controls_active() {
        let up = primary_key(Action::Up).unwrap_or_default();
        let down = primary_key(Action::Down).unwrap_or_default();
        parts.push(tf(
            "common.dialog.win_footer_nav",
            &[("keys", &format!("{up}/{down}/{tab}"))],
        ));
        parts.push(tf(
            "common.dialog.win_footer_slider",
            &[("arrows", arrows), ("select", &enter)],
        ));
    } else {
        parts.push(tf(
            "common.dialog.win_footer_focus",
            &[("keys", &format!("{arrows}/{tab}"))],
        ));
        parts.push(tf("common.dialog.win_footer_select", &[("key", &enter)]));
    }
    if win.sound_controls_active() {
        if win.can_mute_now() {
            parts.push(tf("common.dialog.win_footer_mute_now", &[("key", "x")]));
        }
        let shift_x = KeySpec::ch('X').display();
        let always_key = if win.win_channel.enabled {
            "common.dialog.win_footer_mute_always"
        } else {
            "common.dialog.win_footer_sound_on"
        };
        parts.push(tf(always_key, &[("key", &shift_x)]));
        parts.push(tf("common.dialog.win_footer_volume", &[("keys", "+/-")]));
    }
    let esc = primary_key(Action::Back).unwrap_or_default();
    let esc_key = if win.is_animating(celebration) {
        "common.dialog.win_footer_skip"
    } else {
        "common.dialog.win_footer_close"
    };
    parts.push(tf(esc_key, &[("key", &esc)]));
    parts.join("   ")
}

pub(super) fn max_footer_width(celebration: CelebrationId, win: &WinState, unicode: bool) -> u16 {
    let slider_len = footer_text(celebration, win, WIN_SLIDER, unicode)
        .chars()
        .count();
    let other_len = footer_text(celebration, win, super::win::NEW_GAME, unicode)
        .chars()
        .count();
    u16::try_from(slider_len.max(other_len)).unwrap_or(u16::MAX)
}

pub(super) fn centered_button_rects(
    area: Rect,
    labels: &[(String, bool)],
    marker_columns: u16,
    gap: u16,
) -> Vec<Rect> {
    let widths: Vec<u16> = labels
        .iter()
        .map(|(label, _)| {
            u16::try_from(label.chars().count())
                .unwrap_or(u16::MAX)
                .saturating_add(marker_columns)
        })
        .collect();
    let total: u16 = widths.iter().copied().sum::<u16>().saturating_add(
        gap.saturating_mul(u16::try_from(widths.len().saturating_sub(1)).unwrap_or(0)),
    );
    let mut x = area.x.saturating_add(area.width.saturating_sub(total) / 2);
    widths
        .into_iter()
        .map(|w| {
            let rect = Rect::new(x, area.y, w, 1).intersection(area);
            x = x.saturating_add(w).saturating_add(gap);
            rect
        })
        .collect()
}

pub(super) fn draw_inline_button(
    frame: &mut Frame,
    rect: Rect,
    button: &Button,
    active: bool,
    ctx: &ViewCtx<'_>,
) {
    let (left, right) = dialog::markers(ctx);
    let (text, style) = if button.focused && active {
        (
            format!("{left} {} {right}", button.label),
            ctx.theme.focused_button(),
        )
    } else if active {
        (format!("  {}  ", button.label), ctx.theme.surface())
    } else {
        (
            format!("  {}  ", button.label),
            ctx.theme.style(Token::TextMuted, Token::Surface),
        )
    };
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
        rect,
    );
}

pub(super) fn draw_slider_row(
    frame: &mut Frame,
    area: Rect,
    win: &WinState,
    focused: bool,
    ctx: &ViewCtx<'_>,
) {
    let active = win.sound_controls_active();
    let text = slider_text(win, focused, ctx.glyphs.unicode, area.width);
    let style: Style = if active && focused {
        ctx.theme.focus()
    } else if active {
        ctx.theme.surface()
    } else {
        ctx.theme.style(Token::TextMuted, Token::Surface)
    };
    sound_row::draw(frame, area, &text, style);
}

pub(super) fn draw_muted_wrapped(frame: &mut Frame, area: Rect, text: &str, ctx: &ViewCtx<'_>) {
    frame.render_widget(
        Paragraph::new(text)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true })
            .style(ctx.theme.style(Token::TextMuted, Token::Surface)),
        area,
    );
}

pub(super) fn handle_shortcuts(
    celebration: CelebrationId,
    focus: &mut usize,
    win: &mut WinState,
    key: &KeyEvent,
    action: Option<Action>,
) -> bool {
    if !key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('x') => {
                win.mute_now(celebration, focus);
                return true;
            }
            KeyCode::Char('X') => {
                win.toggle_always(celebration, focus);
                return true;
            }
            _ => {}
        }
    }
    match action {
        Some(Action::RunMore) => {
            win.step_volume(true);
            true
        }
        Some(Action::RunLess) => {
            win.step_volume(false);
            true
        }
        _ => false,
    }
}

pub(super) fn handle_slider_key(
    celebration: CelebrationId,
    focus: &mut usize,
    win: &mut WinState,
    key: &KeyEvent,
    action: Option<Action>,
) -> bool {
    if *focus != WIN_SLIDER || !win.sound_controls_active() {
        return false;
    }
    match sound_row::handle_key(key, action, win.win_channel, false) {
        KeyOutcome::Changed(next) => {
            win.win_channel = next;
            if !next.enabled {
                win.muted_now = true;
            }
            win.repair_focus(celebration, focus);
            true
        }
        KeyOutcome::Consumed => true,
        KeyOutcome::Ignored | KeyOutcome::StartTyping(_) => false,
    }
}

pub(super) struct ControlRects {
    pub slider: Rect,
    pub mute_now: Rect,
    pub mute_always: Rect,
    pub skip: Option<Rect>,
}

pub(super) fn handle_mouse_controls(
    celebration: CelebrationId,
    focus: &mut usize,
    win: &mut WinState,
    rects: &ControlRects,
    event: &MouseEvent,
) -> bool {
    if win.sound_controls_active() {
        let text = slider_text(win, *focus == WIN_SLIDER, true, rects.slider.width);
        win.sound_row.record(&text, rects.slider);
        if let RowOutcome::Handled { changed, .. } =
            win.sound_row.handle_mouse(event, win.win_channel, false)
        {
            *focus = WIN_SLIDER;
            if let Some(next) = changed {
                win.win_channel = next;
                if !next.enabled {
                    win.muted_now = true;
                }
                win.repair_focus(celebration, focus);
            }
            return true;
        }
    }
    let Some(cell) = mouse::left_press(event) else {
        return false;
    };
    if rects.skip.is_some_and(|rect| contains(rect, cell)) {
        win.skip(celebration, focus);
        return true;
    }
    if win.can_mute_now() && contains(rects.mute_now, cell) {
        win.mute_now(celebration, focus);
        return true;
    }
    if win.sound_controls_active() && contains(rects.mute_always, cell) {
        *focus = MUTE_ALWAYS;
        win.toggle_always(celebration, focus);
        return true;
    }
    false
}
