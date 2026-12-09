//! The texts of the win-screen sound controls and Skip button, and the width they need: the labels
//! with their keys, the reason the controls are unavailable, and the footer line.

use super::super::win::WIN_SLIDER;
use super::super::win_sound::WinState;
use super::MUTE_BUTTON_GAP;
use crate::action::Action;
use crate::audio::ChannelSettings;
use crate::i18n::{t, tf};
use crate::input::{KeySpec, primary_key};
use crate::screens::settings::unavailable_reason_key;
use crate::widgets::slider::TRACK_WIDTH;
use crate::widgets::sound_row;

pub(super) fn slider_text(win: &WinState, focused: bool, unicode: bool, width: u16) -> String {
    let active = win.sound_controls_active();
    let mark = if !active || !focused {
        " "
    } else if unicode {
        "►"
    } else {
        ">"
    };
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

pub(in crate::widgets::overlay) fn slider_wanted_width() -> u16 {
    let name = t("settings.row.win_enabled");
    let sample = sound_row::value_text(ChannelSettings::default(), TRACK_WIDTH, true, None);
    u16::try_from(name.chars().count() + sample.chars().count() + 8).unwrap_or(u16::MAX)
}

pub(in crate::widgets::overlay) fn mute_now_label(win: &WinState) -> String {
    if win.can_mute_now() {
        tf("common.dialog.win_mute_now", &[("key", "x")])
    } else if win.sound_controls_active() && win.win_channel.enabled && win.muted_now {
        t("common.dialog.win_muted_now").into_owned()
    } else {
        t("common.dialog.win_mute_now_plain").into_owned()
    }
}

pub(in crate::widgets::overlay) fn mute_always_label(win: &WinState) -> String {
    let shift_x = KeySpec::ch('X').display();
    if !win.sound_controls_active() {
        t("common.dialog.win_mute_always_plain").into_owned()
    } else if win.win_channel.enabled {
        tf("common.dialog.win_mute_always", &[("key", &shift_x)])
    } else {
        tf("common.dialog.win_sound_on", &[("key", &shift_x)])
    }
}

pub(in crate::widgets::overlay) fn skip_label() -> String {
    let esc = primary_key(Action::Back).unwrap_or_default();
    tf("common.dialog.win_skip", &[("key", &esc)])
}

fn cols(text: &str) -> u16 {
    u16::try_from(text.chars().count()).unwrap_or(u16::MAX)
}

pub(in crate::widgets::overlay) fn mute_row_max_width(win: &WinState, marker_columns: u16) -> u16 {
    let shift_x = KeySpec::ch('X').display();
    let left_max = if win.sound_controls_active() {
        cols(&tf("common.dialog.win_mute_now", &[("key", "x")]))
            .max(cols(&t("common.dialog.win_muted_now")))
            .max(cols(&t("common.dialog.win_mute_now_plain")))
    } else {
        cols(&t("common.dialog.win_mute_now_plain"))
    };
    let right_max = if win.sound_controls_active() {
        cols(&tf("common.dialog.win_mute_always", &[("key", &shift_x)])).max(cols(&tf(
            "common.dialog.win_sound_on",
            &[("key", &shift_x)],
        )))
    } else {
        cols(&t("common.dialog.win_mute_always_plain"))
    };
    left_max
        .saturating_add(marker_columns)
        .saturating_add(MUTE_BUTTON_GAP)
        .saturating_add(right_max)
        .saturating_add(marker_columns)
}

pub(in crate::widgets::overlay) fn reason_text(win: &WinState) -> Option<String> {
    if !win.audio_status.is_ready() {
        unavailable_reason_key(win.audio_status).map(|key| t(key).into_owned())
    } else if !win.sound_enabled {
        Some(t("common.dialog.win_sound_off").into_owned())
    } else {
        None
    }
}

fn build_footer(win: &WinState, slider_focused: bool, unicode: bool, animating: bool) -> String {
    let mut parts = Vec::new();
    let tab = primary_key(Action::FocusNext).unwrap_or_default();
    let enter = primary_key(Action::Select).unwrap_or_default();
    let arrows = if unicode { "◄ ►" } else { "< >" };
    if slider_focused && win.sound_controls_active() {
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
        if win.sound_controls_active() {
            parts.push(tf("common.dialog.win_footer_volume", &[("keys", "+/-")]));
        }
    }
    let esc = primary_key(Action::Back).unwrap_or_default();
    let esc_key = if animating {
        "common.dialog.win_footer_skip"
    } else {
        "common.dialog.win_footer_close"
    };
    parts.push(tf(esc_key, &[("key", &esc)]));
    parts.join("   ")
}

pub(in crate::widgets::overlay) fn footer_text(
    win: &WinState,
    focus: usize,
    unicode: bool,
) -> String {
    build_footer(win, focus == WIN_SLIDER, unicode, win.is_animating())
}

pub(in crate::widgets::overlay) fn max_footer_width(win: &WinState, unicode: bool) -> u16 {
    let cases = [
        (true, win.has_animation),
        (true, false),
        (false, win.has_animation),
        (false, false),
    ];
    cases
        .into_iter()
        .map(|(slider_focus, anim)| cols(&build_footer(win, slider_focus, unicode, anim)))
        .max()
        .unwrap_or(0)
}
