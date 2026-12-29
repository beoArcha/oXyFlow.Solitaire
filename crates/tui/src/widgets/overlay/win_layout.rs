//! Layout calculation for the win screen so every state keeps frame and button positions fixed.

use ratatui::layout::{Margin, Rect};

use super::dialog::{self, Button, Geometry};
use super::win::{MENU, NEW_GAME, SAME_SEED, SAME_SEED_KEY, WIN_TITLE_KEY, WinDialog};
use super::win_controls::{
    MUTE_BUTTON_GAP, max_key_line_width, mute_always_button, mute_now_button, mute_now_width,
    mute_row_max_width, reason_text, skip_button, slider_wanted_width,
};
use super::win_sound::WinState;
use super::{MENU_KEY, NEW_GAME_KEY};
use crate::celebration;
use crate::clock::format_elapsed;
use crate::game_ui::variant_label_key;
use crate::i18n::{t, tf};
use crate::layout::InterfaceSize;
use crate::widgets::controls::button;

/// Rows of the spacer between the text and the sound slider.
const TEXT_SLIDER_GAP_ROWS: u16 = 1;
/// Rows of the win-volume slider row.
const SLIDER_ROWS: u16 = 1;
/// Rows of the Mute now and Mute always button row.
const MUTE_ROW_ROWS: u16 = 1;
/// Rows of the Skip button while the celebration animates.
const SKIP_ROWS: u16 = 1;
/// Rows of the key line.
const KEY_LINE_ROWS: u16 = 1;

pub(super) struct ControlRects {
    pub slider: Rect,
    pub mute_now: Rect,
    pub mute_always: Rect,
    pub skip: Option<Rect>,
}

pub(super) struct WinLayout {
    pub geometry: Geometry,
    pub text_lines: Vec<String>,
    /// With the margin that [`dialog::draw_lines`] takes off on each side.
    pub text_rect: Rect,
    pub picture: &'static [&'static str],
    pub picture_rect: Rect,
    pub controls: ControlRects,
    pub reason_rect: Option<Rect>,
    pub footer_rect: Rect,
    pub reason: Option<String>,
}

pub(super) fn main_buttons(focus: usize) -> Vec<Button> {
    [
        (NEW_GAME_KEY, NEW_GAME),
        (SAME_SEED_KEY, SAME_SEED),
        (MENU_KEY, MENU),
    ]
    .into_iter()
    .map(|(key, index)| Button::new(t(key), index == focus))
    .collect()
}

fn body_lines(dialog: &WinDialog, unicode: bool) -> (Vec<String>, u16) {
    let WinDialog {
        summary,
        best,
        celebration,
        win,
        ..
    } = dialog;
    let spec = celebration::spec(*celebration);
    let mut lines = vec![t("common.dialog.win_body").into_owned()];
    let picture_rows = win.current_frame(*celebration).lines(unicode).len();
    lines.extend(std::iter::repeat_n(String::new(), picture_rows));
    lines.push(t(spec.caption_key).into_owned());
    lines.push(tf(
        "help.overlay.win_time",
        &[("time", &format_elapsed(summary.elapsed))],
    ));
    lines.push(tf(
        "common.dialog.win_moves",
        &[("moves", &summary.moves.to_string())],
    ));
    if let Some(variant) = summary.variant {
        let game = t(&variant_label_key(variant)).into_owned();
        if best.time {
            lines.push(tf("help.overlay.best_time", &[("game", &game)]));
        }
        if best.moves {
            lines.push(tf("help.overlay.best_moves", &[("game", &game)]));
        }
    }
    let widest_frame = win
        .frames
        .iter()
        .flat_map(|f| f.lines(unicode).iter())
        .map(|l| dialog::columns_of(l))
        .max()
        .unwrap_or(0);
    let widest = lines
        .iter()
        .map(|l| dialog::columns_of(l))
        .max()
        .unwrap_or(0)
        .max(widest_frame);
    (lines, widest)
}

/// The cells of the Mute now button in the `slot` that is wide enough for either word on it.
fn mute_now_place(win: &WinState, slot: Rect) -> Rect {
    let mute_now = mute_now_button(win);
    if win.can_mute_now() {
        button::centred_in(slot, mute_now.width())
    } else {
        mute_now.unavailable_place(slot)
    }
}

/// Where everything of `dialog` is, for drawing and for finding what a click hits.
pub(super) fn layout_for(
    area: Rect,
    dialog: &WinDialog,
    unicode: bool,
    size: InterfaceSize,
) -> WinLayout {
    let (text_lines, widest_lines) = body_lines(dialog, unicode);
    let (focus, win) = (dialog.focus, &dialog.win);
    let buttons = main_buttons(focus);
    let title = t(WIN_TITLE_KEY);
    let reason = reason_text(win);
    let animating = win.is_animating();
    let sound_active = win.sound_controls_active();
    let mute_width = if sound_active {
        mute_row_max_width()
    } else {
        0
    };

    let resolved = size.fit(|scale| {
        let min_inner = dialog::buttons_width(&buttons, scale.dialog)
            .max(mute_width)
            .max(dialog::columns_of(&title).saturating_add(dialog::TITLE_PADDING_COLUMNS))
            .max(scale.dialog.min_columns);
        min_inner.saturating_add(scale.dialog.chrome_columns) <= area.width
    });
    let scale = resolved.scale().dialog;
    let widest_body = widest_lines.min(scale.max_text_columns);
    let skip_width = if win.has_animation {
        skip_button().width()
    } else {
        0
    };
    let slider_width = if sound_active {
        slider_wanted_width()
    } else {
        0
    };
    let footer_target =
        max_key_line_width(win).min(area.width.saturating_sub(scale.chrome_columns));
    let wanted_inner = widest_body
        .max(dialog::buttons_width(&buttons, scale))
        .max(slider_width)
        .max(mute_width)
        .max(skip_width)
        .max(footer_target)
        .max(dialog::columns_of(&title).saturating_add(dialog::TITLE_PADDING_COLUMNS))
        .max(scale.min_columns);
    let wanted = wanted_inner
        .saturating_add(scale.chrome_columns)
        .min(area.width);
    let text_width = wanted.saturating_sub(scale.chrome_columns).max(1);
    let text_rows: u16 = text_lines
        .iter()
        .map(|l| dialog::wrapped_rows(l, text_width))
        .sum();
    let skip_rows = if win.has_animation { SKIP_ROWS } else { 0 };
    let sound_rows = if sound_active {
        SLIDER_ROWS + MUTE_ROW_ROWS
    } else {
        0
    };
    let reason_rows = reason
        .as_ref()
        .map_or(0, |text| dialog::wrapped_rows(text, text_width));
    let body_rows =
        text_rows + TEXT_SLIDER_GAP_ROWS + sound_rows + skip_rows + reason_rows + KEY_LINE_ROWS;

    let geometry = dialog::boxed_for(area, wanted, body_rows, &buttons, resolved);
    let inner = geometry.body.inner(Margin::new(1, 0));
    let mut y = inner.y;
    let text_rect = Rect {
        height: text_rows,
        ..geometry.body
    }
    .intersection(geometry.body);
    let heading_rows = text_lines
        .first()
        .map_or(0, |line| dialog::wrapped_rows(line, text_width));
    let picture = win.current_frame(dialog.celebration).lines(unicode);
    let picture_rect = Rect::new(
        inner.x,
        y.saturating_add(heading_rows),
        inner.width,
        u16::try_from(picture.len()).unwrap_or(u16::MAX),
    )
    .intersection(text_rect);
    y = y.saturating_add(text_rows + TEXT_SLIDER_GAP_ROWS);
    let slider = if sound_active {
        Rect::new(inner.x, y, inner.width, SLIDER_ROWS).intersection(geometry.body)
    } else {
        Rect::default()
    };
    let slider_rows = if sound_active { SLIDER_ROWS } else { 0 };
    y = y.saturating_add(slider_rows);
    let mute_row = Rect::new(inner.x, y, inner.width, MUTE_ROW_ROWS).intersection(geometry.body);
    let mute_rects = if sound_active {
        let widths = [mute_now_width(), mute_always_button(win).width()];
        let mut places = button::place(mute_row, &[&widths], MUTE_BUTTON_GAP);
        if let Some(slot) = places.first_mut() {
            *slot = mute_now_place(win, *slot);
        }
        places
    } else {
        vec![Rect::default(), Rect::default()]
    };
    y = y.saturating_add(sound_rows.saturating_sub(slider_rows));
    let skip = if win.has_animation {
        let row = Rect::new(inner.x, y, inner.width, SKIP_ROWS).intersection(geometry.body);
        y = y.saturating_add(SKIP_ROWS);
        animating.then(|| {
            button::place(row, &[&[skip_width]], 0)
                .into_iter()
                .next()
                .unwrap_or_default()
        })
    } else {
        None
    };
    let reason_rect = (reason_rows > 0).then(|| {
        let rect = Rect::new(inner.x, y, inner.width, reason_rows).intersection(geometry.body);
        y = y.saturating_add(reason_rows);
        rect
    });
    let footer_rect = Rect::new(inner.x, y, inner.width, KEY_LINE_ROWS).intersection(geometry.body);

    WinLayout {
        geometry,
        text_lines,
        text_rect,
        picture,
        picture_rect,
        controls: ControlRects {
            slider,
            mute_now: mute_rects.first().copied().unwrap_or_default(),
            mute_always: mute_rects.get(1).copied().unwrap_or_default(),
            skip,
        },
        reason_rect,
        footer_rect,
        reason,
    }
}
