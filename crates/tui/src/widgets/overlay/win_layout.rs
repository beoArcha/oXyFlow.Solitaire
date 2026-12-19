//! Layout calculation for the win screen so every state keeps frame and button positions fixed.

use std::time::{Duration, Instant};

use oxysol_core::Variant;
use ratatui::layout::{Margin, Rect};

use super::dialog::{self, Button, Geometry};
use super::win::{MENU, NEW_GAME, PersonalBest, SAME_SEED, WIN_TITLE_KEY};
use super::win_controls::{
    MUTE_BUTTON_GAP, footer_text, max_footer_width, mute_always_label, mute_now_label,
    mute_row_max_width, reason_text, skip_label, slider_wanted_width,
};
use super::win_sound::WinState;
use super::{MENU_KEY, NEW_GAME_KEY};
use crate::celebration::{self, CelebrationId};
use crate::clock::format_elapsed;
use crate::i18n::{t, tf};
use crate::layout::InterfaceSize;
use crate::screens::board::BoardScreen;
use crate::screens::variant_label_key;

/// Rows of the spacer between the text and the sound slider.
const TEXT_SLIDER_GAP_ROWS: u16 = 1;
/// Rows of the win-volume slider row.
const SLIDER_ROWS: u16 = 1;
/// Rows of the Mute now and Mute always button row.
const MUTE_ROW_ROWS: u16 = 1;
/// Rows of the Skip button while the celebration animates.
const SKIP_ROWS: u16 = 1;

fn centered_button_rects(
    area: Rect,
    labels: &[String],
    marker_columns: u16,
    gap: u16,
) -> Vec<Rect> {
    let widths: Vec<u16> = labels
        .iter()
        .map(|label| dialog::columns_of(label).saturating_add(marker_columns))
        .collect();
    let gaps = u16::try_from(widths.len().saturating_sub(1)).unwrap_or(0);
    let total: u16 = widths
        .iter()
        .copied()
        .sum::<u16>()
        .saturating_add(gap.saturating_mul(gaps));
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
    pub footer: String,
    pub reason: Option<String>,
}

pub(super) fn main_buttons(focus: usize) -> Vec<Button> {
    [
        (NEW_GAME_KEY, NEW_GAME),
        ("help.overlay.same_seed", SAME_SEED),
        (MENU_KEY, MENU),
    ]
    .into_iter()
    .map(|(key, index)| Button {
        label: t(key).into_owned(),
        focused: index == focus,
    })
    .collect()
}

fn body_lines(
    elapsed: Duration,
    moves: usize,
    variant: Option<Variant>,
    best: PersonalBest,
    celebration: CelebrationId,
    win: &WinState,
    unicode: bool,
) -> (Vec<String>, u16) {
    let spec = celebration::spec(celebration);
    let mut lines = vec![t("common.dialog.win_body").into_owned()];
    let picture_rows = win.current_frame(celebration).lines(unicode).len();
    lines.extend(std::iter::repeat_n(String::new(), picture_rows));
    lines.push(t(spec.caption_key).into_owned());
    lines.push(tf(
        "help.overlay.win_time",
        &[("time", &format_elapsed(elapsed))],
    ));
    lines.push(tf(
        "common.dialog.win_moves",
        &[("moves", &moves.to_string())],
    ));
    if let Some(variant) = variant {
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

#[allow(
    clippy::too_many_arguments,
    reason = "computes unified win-dialog geometry for both draw and mouse hit-testing"
)]
pub(super) fn layout_for(
    area: Rect,
    board: &BoardScreen,
    now: Instant,
    focus: usize,
    best: PersonalBest,
    celebration: CelebrationId,
    win: &WinState,
    unicode: bool,
    size: InterfaceSize,
) -> WinLayout {
    let (moves, variant) = board
        .session()
        .map_or((0, None), |s| (s.moves_made(), Some(s.variant())));
    let (text_lines, widest_lines) = body_lines(
        board.elapsed(now),
        moves,
        variant,
        best,
        celebration,
        win,
        unicode,
    );
    let buttons = main_buttons(focus);
    let title = t(WIN_TITLE_KEY);
    let reason = reason_text(win);
    let footer = footer_text(win, focus, unicode);
    let animating = win.is_animating();

    let resolved = size.fit(|scale| {
        let min_inner = dialog::buttons_width(&buttons, scale.dialog)
            .max(mute_row_max_width(win, scale.dialog.marker_columns))
            .max(dialog::columns_of(&title).saturating_add(dialog::TITLE_PADDING_COLUMNS))
            .max(scale.dialog.min_columns);
        min_inner.saturating_add(scale.dialog.chrome_columns) <= area.width
    });
    let scale = resolved.scale().dialog;
    let widest_body = widest_lines.min(scale.max_text_columns);
    let skip_width = if win.has_animation {
        dialog::columns_of(&skip_label()).saturating_add(scale.marker_columns)
    } else {
        0
    };
    let footer_target =
        max_footer_width(win, unicode).min(area.width.saturating_sub(scale.chrome_columns));
    let wanted_inner = widest_body
        .max(dialog::buttons_width(&buttons, scale))
        .max(slider_wanted_width())
        .max(mute_row_max_width(win, scale.marker_columns))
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
    let reason_rows = reason
        .as_ref()
        .map_or(0, |text| dialog::wrapped_rows(text, text_width));
    let footer_rows = dialog::wrapped_rows(&footer, text_width);
    let body_rows = text_rows
        + TEXT_SLIDER_GAP_ROWS
        + SLIDER_ROWS
        + MUTE_ROW_ROWS
        + skip_rows
        + reason_rows
        + footer_rows;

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
    let picture = win.current_frame(celebration).lines(unicode);
    let picture_rect = Rect::new(
        inner.x,
        y.saturating_add(heading_rows),
        inner.width,
        u16::try_from(picture.len()).unwrap_or(u16::MAX),
    )
    .intersection(text_rect);
    y = y.saturating_add(text_rows + TEXT_SLIDER_GAP_ROWS);
    let slider = Rect::new(inner.x, y, inner.width, SLIDER_ROWS).intersection(geometry.body);
    y = y.saturating_add(SLIDER_ROWS);
    let mute_row = Rect::new(inner.x, y, inner.width, MUTE_ROW_ROWS).intersection(geometry.body);
    let mute_rects = centered_button_rects(
        mute_row,
        &[mute_now_label(win), mute_always_label(win)],
        scale.marker_columns,
        MUTE_BUTTON_GAP,
    );
    y = y.saturating_add(MUTE_ROW_ROWS);
    let skip = if win.has_animation {
        let row = Rect::new(inner.x, y, inner.width, SKIP_ROWS).intersection(geometry.body);
        y = y.saturating_add(SKIP_ROWS);
        animating.then(|| {
            centered_button_rects(row, &[skip_label()], scale.marker_columns, 0)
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
    let footer_rect = Rect::new(inner.x, y, inner.width, footer_rows).intersection(geometry.body);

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
        footer,
        reason,
    }
}
