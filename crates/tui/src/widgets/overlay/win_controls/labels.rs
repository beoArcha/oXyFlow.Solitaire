//! The texts of the win-screen sound controls and Skip button, and the width they need: the labels
//! with their keys, the reason the controls are unavailable, and the key line.

use std::borrow::Cow;

use super::super::dialog;
use super::super::win::{
    MENU, MUTE_ALWAYS, MUTE_NOW, NEW_GAME, SAME_SEED, SAME_SEED_KEY, SKIP, WIN_SLIDER,
};
use super::super::win_sound::WinState;
use super::{MUTE_ALWAYS_SHORTCUT, MUTE_BUTTON_GAP, MUTE_NOW_SHORTCUT};
use crate::action::{BoardCommand, Nav};
use crate::audio::ChannelSettings;
use crate::i18n::t;
use crate::input::KeySpec;
use crate::text::width as text_width;
use crate::widgets::controls::button::{Button, row_width};
use crate::widgets::controls::keys::{CHOOSE_KEY, KeyLine, TOGGLE_KEY, VOLUME_KEY};
use crate::widgets::slider::TRACK_WIDTH;
use crate::widgets::sound_row;

const WIN_ENABLED_KEY: &str =
    crate::settings::SoundSlider::Channel(crate::audio::AudioChannel::WinMusic).label_key();
const MUTE_NOW_KEY: &str = "common.dialog.win_mute_now";
const MUTED_NOW_KEY: &str = "common.dialog.win_muted_now";
const MUTE_ALWAYS_KEY: &str = "common.dialog.win_mute_always";
const SOUND_ON_KEY: &str = "common.dialog.win_sound_on";
const SKIP_KEY: &str = "common.dialog.win_skip";
pub(crate) const WON_NO_UNDO_KEY: &str = "board.status.won_no_undo";

/// Columns besides the row name and the value text in a slider row, leaving a two-column margin.
const SLIDER_ROW_CHROME_COLUMNS: usize = 6;
/// Columns added to the row name and a full sample value to ask for the slider row width.
const SLIDER_WANTED_CHROME_COLUMNS: usize = 8;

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
    let sample = sound_row::value_text(ChannelSettings::FULL, TRACK_WIDTH, true, None);
    u16::try_from(text_width(&name) + text_width(&sample) + SLIDER_WANTED_CHROME_COLUMNS)
        .unwrap_or(u16::MAX)
}

/// The button that silences this win. It says so once it has done that, and then cannot be used.
pub(in crate::widgets::overlay) fn mute_now_button(win: &WinState) -> Button {
    let word = if win.win_channel.enabled && win.muted_now {
        MUTED_NOW_KEY
    } else {
        MUTE_NOW_KEY
    };
    Button::with_own_key(KeySpec::ch(MUTE_NOW_SHORTCUT), t(word))
}

/// The button that turns the win sound off or on for every later win.
pub(in crate::widgets::overlay) fn mute_always_button(win: &WinState) -> Button {
    mute_always_with(if win.win_channel.enabled {
        MUTE_ALWAYS_KEY
    } else {
        SOUND_ON_KEY
    })
}

fn mute_always_with(word: &str) -> Button {
    Button::with_own_key(KeySpec::ch(MUTE_ALWAYS_SHORTCUT), t(word))
}

pub(in crate::widgets::overlay) fn skip_button() -> Button {
    Button::with_key(Nav::Back, t(SKIP_KEY))
}

/// Columns of the Mute now button, the same with either word on it.
pub(in crate::widgets::overlay) fn mute_now_width() -> u16 {
    let usable = Button::with_own_key(KeySpec::ch(MUTE_NOW_SHORTCUT), t(MUTE_NOW_KEY));
    usable.width().max(Button::new(t(MUTED_NOW_KEY)).width())
}

pub(in crate::widgets::overlay) fn mute_row_max_width() -> u16 {
    let always = mute_always_with(MUTE_ALWAYS_KEY).width();
    let sound_on = mute_always_with(SOUND_ON_KEY).width();
    row_width(&[mute_now_width(), always.max(sound_on)], MUTE_BUTTON_GAP)
}

pub(in crate::widgets::overlay) fn reason_text(win: &WinState) -> Option<String> {
    if !win.audio_status.is_ready() {
        win.audio_status
            .unavailable_reason_key()
            .map(|key| t(key).into_owned())
    } else if !win.sound_enabled {
        Some(t("common.dialog.win_sound_off").into_owned())
    } else {
        None
    }
}

/// The word after `Enter` while the control at `focus` has the focus; nothing on the volume row.
fn press_word(win: &WinState, focus: usize) -> Option<Cow<'static, str>> {
    let key = match focus {
        NEW_GAME => super::super::NEW_GAME_KEY,
        SAME_SEED => SAME_SEED_KEY,
        MENU => super::super::MENU_KEY,
        SKIP => SKIP_KEY,
        MUTE_NOW => MUTE_NOW_KEY,
        MUTE_ALWAYS if win.win_channel.enabled => MUTE_ALWAYS_KEY,
        MUTE_ALWAYS => SOUND_ON_KEY,
        _ => return None,
    };
    Some(t(key))
}

fn key_line_for(win: &WinState, focus: usize, animating: bool) -> KeyLine {
    let line = KeyLine::default();
    let line = match press_word(win, focus) {
        Some(word) => {
            let line = line
                .several(&[Nav::Left, Nav::Right], &t(CHOOSE_KEY))
                .may_drop()
                .one(Nav::Select, &word);
            if win.sound_controls_active() {
                line.several(
                    &[BoardCommand::RunMore, BoardCommand::RunLess],
                    &t(VOLUME_KEY),
                )
            } else {
                line
            }
        }
        None => line
            .several(&[Nav::Up, Nav::Down], &t(CHOOSE_KEY))
            .may_drop()
            .several(&[Nav::Left, Nav::Right], &t(VOLUME_KEY))
            .one(Nav::Select, &t(TOGGLE_KEY)),
    };
    if animating {
        line
    } else {
        line.one(Nav::Back, &t(super::super::CLOSE_KEY))
    }
}

/// The keys at `focus`. While the celebration runs, Esc is on the Skip button.
pub(in crate::widgets::overlay) fn key_line(win: &WinState, focus: usize) -> KeyLine {
    key_line_for(win, focus, win.is_animating())
}

/// Why the undo key does nothing here, after it was pressed; it replaces the key line.
pub(in crate::widgets::overlay) fn undo_note(win: &WinState) -> Option<Cow<'static, str>> {
    win.undo_note.then(|| t(WON_NO_UNDO_KEY))
}

/// Columns that keep the frame as wide in every state. The sound buttons are left out: their
/// longer words take the place of the hint for moving.
pub(in crate::widgets::overlay) fn max_key_line_width(win: &WinState) -> u16 {
    let sound = win.sound_controls_active().then_some(WIN_SLIDER);
    let skip = win.has_animation.then_some(SKIP);
    [NEW_GAME, SAME_SEED, MENU]
        .into_iter()
        .chain(sound)
        .chain(skip)
        .map(|focus| key_line_for(win, focus, false).width())
        .fold(dialog::columns_of(&t(WON_NO_UNDO_KEY)), u16::max)
}
