//! Rendering, input and text helpers for the win-screen sound controls and Skip button. The texts
//! and their widths are in `win_controls/labels.rs`, the drawing in `win_controls/draw.rs` and the
//! key and mouse handling in `win_controls/input.rs`.

mod draw;
mod input;
mod labels;

pub(super) use self::draw::{draw_inline_button, draw_muted_wrapped, draw_slider_row};
#[cfg(feature = "dev")]
pub(super) use self::input::record_slider;
pub(super) use self::input::{handle_mouse_controls, handle_shortcuts, handle_slider_key};
pub(super) use self::labels::{
    footer_text, max_footer_width, mute_always_label, mute_now_label, mute_row_max_width,
    reason_text, skip_label, slider_wanted_width,
};

/// Columns between the Mute now and Mute always buttons.
pub(super) const MUTE_BUTTON_GAP: u16 = 2;
/// Key that mutes the win sound now.
pub(super) const MUTE_NOW_SHORTCUT: char = 'x';
/// Key that toggles the win sound for future wins.
pub(super) const MUTE_ALWAYS_SHORTCUT: char = 'X';
