//! The texts of the win-screen sound controls and Skip button, and the width they need: the labels
//! with their keys, the reason the controls are unavailable, and the footer line.

use super::super::dialog;
use super::super::win::WIN_SLIDER;
use super::super::win_sound::WinState;
use super::{MUTE_ALWAYS_SHORTCUT, MUTE_BUTTON_GAP, MUTE_NOW_SHORTCUT};
use crate::action::Nav;
use crate::audio::ChannelSettings;
use crate::i18n::{t, tf};
use crate::input::{KeySpec, primary_key};
use crate::screens::settings::unavailable_reason_key;
use crate::widgets::slider::TRACK_WIDTH;
use crate::widgets::sound_row;
use crate::widgets::text::width as text_width;

const WIN_ENABLED_KEY: &str = "settings.row.win_enabled";
const MUTE_NOW_KEY: &str = "common.dialog.win_mute_now";
const MUTE_NOW_PLAIN_KEY: &str = "common.dialog.win_mute_now_plain";
const MUTED_NOW_KEY: &str = "common.dialog.win_muted_now";
const MUTE_ALWAYS_KEY: &str = "common.dialog.win_mute_always";
const MUTE_ALWAYS_PLAIN_KEY: &str = "common.dialog.win_mute_always_plain";
const SOUND_ON_KEY: &str = "common.dialog.win_sound_on";
const WON_NO_UNDO_KEY: &str = "board.status.won_no_undo";

/// Columns besides the row name and the value text in a slider row, leaving a two-column margin.
const SLIDER_ROW_CHROME_COLUMNS: usize = 6;
/// Columns added to the row name and a full sample value to ask for the slider row width.
const SLIDER_WANTED_CHROME_COLUMNS: usize = 8;
/// Gap between the footer hint groups.
const FOOTER_GAP: &str = "   ";

pub(super) fn slider_text(win: &WinState, focused: bool, unicode: bool, width: u16) -> String {
    let active = win.sound_controls_active();
    let mark = if !active || !focused {
        " "
    } else if unicode {
        "►"
    } else {
        ">"
    };
    let name = t(WIN_ENABLED_KEY);
    let used = u16::try_from(text_width(&name) + SLIDER_ROW_CHROME_COLUMNS).unwrap_or(u16::MAX);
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
    let name = t(WIN_ENABLED_KEY);
    let sample = sound_row::value_text(ChannelSettings::default(), TRACK_WIDTH, true, None);
    u16::try_from(text_width(&name) + text_width(&sample) + SLIDER_WANTED_CHROME_COLUMNS)
        .unwrap_or(u16::MAX)
}

pub(in crate::widgets::overlay) fn mute_now_label(win: &WinState) -> String {
    if win.can_mute_now() {
        let key = MUTE_NOW_SHORTCUT.to_string();
        tf(MUTE_NOW_KEY, &[("key", &key)])
    } else if win.sound_controls_active() && win.win_channel.enabled && win.muted_now {
        t(MUTED_NOW_KEY).into_owned()
    } else {
        t(MUTE_NOW_PLAIN_KEY).into_owned()
    }
}

pub(in crate::widgets::overlay) fn mute_always_label(win: &WinState) -> String {
    let shift_x = KeySpec::ch(MUTE_ALWAYS_SHORTCUT).display();
    if !win.sound_controls_active() {
        t(MUTE_ALWAYS_PLAIN_KEY).into_owned()
    } else if win.win_channel.enabled {
        tf(MUTE_ALWAYS_KEY, &[("key", &shift_x)])
    } else {
        tf(SOUND_ON_KEY, &[("key", &shift_x)])
    }
}

pub(in crate::widgets::overlay) fn skip_label() -> String {
    let esc = primary_key(Nav::Back).unwrap_or_default();
    tf("common.dialog.win_skip", &[("key", &esc)])
}

pub(in crate::widgets::overlay) fn mute_row_max_width(win: &WinState, marker_columns: u16) -> u16 {
    let mute_now = MUTE_NOW_SHORTCUT.to_string();
    let shift_x = KeySpec::ch(MUTE_ALWAYS_SHORTCUT).display();
    let left_max = if win.sound_controls_active() {
        dialog::columns_of(&tf(MUTE_NOW_KEY, &[("key", &mute_now)]))
            .max(dialog::columns_of(&t(MUTED_NOW_KEY)))
            .max(dialog::columns_of(&t(MUTE_NOW_PLAIN_KEY)))
    } else {
        dialog::columns_of(&t(MUTE_NOW_PLAIN_KEY))
    };
    let right_max = if win.sound_controls_active() {
        dialog::columns_of(&tf(MUTE_ALWAYS_KEY, &[("key", &shift_x)]))
            .max(dialog::columns_of(&tf(SOUND_ON_KEY, &[("key", &shift_x)])))
    } else {
        dialog::columns_of(&t(MUTE_ALWAYS_PLAIN_KEY))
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
    let tab = primary_key(Nav::FocusNext).unwrap_or_default();
    let enter = primary_key(Nav::Select).unwrap_or_default();
    let arrows = if unicode { "◄ ►" } else { "< >" };
    if slider_focused && win.sound_controls_active() {
        let up = primary_key(Nav::Up).unwrap_or_default();
        let down = primary_key(Nav::Down).unwrap_or_default();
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
    let esc = primary_key(Nav::Back).unwrap_or_default();
    let esc_key = if animating {
        "common.dialog.win_footer_skip"
    } else {
        "common.dialog.win_footer_close"
    };
    parts.push(tf(esc_key, &[("key", &esc)]));
    parts.join(FOOTER_GAP)
}

pub(in crate::widgets::overlay) fn footer_text(
    win: &WinState,
    focus: usize,
    unicode: bool,
) -> String {
    if win.undo_note {
        return t(WON_NO_UNDO_KEY).into_owned();
    }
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
        .map(|(slider_focus, anim)| {
            dialog::columns_of(&build_footer(win, slider_focus, unicode, anim))
        })
        .max()
        .unwrap_or(0)
        .max(dialog::columns_of(&t(WON_NO_UNDO_KEY)))
}
