//! The win screen: celebration animation, Skip, win-sound controls, elapsed time, move count,
//! personal bests, and "New game", "Same seed" or "Menu".

use std::time::{Duration, Instant};

use oxysol_core::Variant;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Margin, Rect};

use super::dialog::{self, Button, Geometry};
use super::win_controls::{
    ControlRects, centered_button_rects, draw_inline_button, draw_muted_wrapped, draw_slider_row,
    footer_text, handle_mouse_controls, handle_shortcuts, handle_slider_key, max_footer_width,
    mute_always_label, mute_now_label, mute_row_wanted_width, reason_text, skip_label,
    slider_wanted_width,
};
use crate::action::Action;
use crate::app::{Modal, Screen};
use crate::celebration::{self, CelebrationId};
use crate::clock::format_elapsed;
use crate::i18n::{t, tf};
use crate::layout::{DialogScale, InterfaceSize};
use crate::screens::board::BoardScreen;
use crate::screens::focus::tab_forward;
use crate::screens::{Effect, ViewCtx, variant_label_key};

pub use super::win_sound::WinState;

/// The index of "New game".
pub const NEW_GAME: usize = 0;
/// The index of "Same seed".
pub const SAME_SEED: usize = 1;
/// The index of "Menu".
pub const MENU: usize = 2;
/// Focus index for the Skip button while the animation runs.
pub const SKIP: usize = 3;
/// Focus index for the win-volume slider row.
pub const WIN_SLIDER: usize = 4;
/// Focus index for the "Mute now" button.
pub const MUTE_NOW: usize = 5;
/// Focus index for the "Mute always" / "Win sound on" button.
pub const MUTE_ALWAYS: usize = 6;

const MUTE_BUTTON_GAP: u16 = 2;

/// Whether the time and the move count of the game beat its variant's earlier wins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PersonalBest {
    pub time: bool,
    pub moves: bool,
}

#[derive(Debug, Clone)]
struct WinLayout {
    geometry: Geometry,
    text_lines: Vec<String>,
    text_rect: Rect,
    slider_rect: Rect,
    mute_now_rect: Rect,
    mute_always_rect: Rect,
    skip_rect: Option<Rect>,
    reason_rect: Option<Rect>,
    footer_rect: Rect,
    footer: String,
    reason: Option<String>,
}

fn columns_of(text: &str) -> u16 {
    u16::try_from(text.chars().count()).unwrap_or(u16::MAX)
}

fn body_lines(
    elapsed: Duration,
    moves: usize,
    variant: Option<Variant>,
    best: PersonalBest,
    celebration: CelebrationId,
    win: &WinState,
    unicode: bool,
) -> Vec<String> {
    let spec = celebration::spec(celebration);
    let mut lines = vec![t("common.dialog.win_body").into_owned()];
    lines.extend(
        win.current_frame(celebration)
            .lines(unicode)
            .iter()
            .map(|line| (*line).to_owned()),
    );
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
        let game = t(variant_label_key(variant)).into_owned();
        if best.time {
            lines.push(tf("help.overlay.best_time", &[("game", &game)]));
        }
        if best.moves {
            lines.push(tf("help.overlay.best_moves", &[("game", &game)]));
        }
    }
    lines
}

fn main_buttons(focus: usize) -> Vec<Button> {
    [
        ("help.overlay.new_game", NEW_GAME),
        ("help.overlay.same_seed", SAME_SEED),
        ("help.overlay.menu", MENU),
    ]
    .into_iter()
    .map(|(key, index)| Button {
        label: t(key).into_owned(),
        focused: index == focus,
    })
    .collect()
}

fn buttons_width(buttons: &[Button], scale: DialogScale) -> u16 {
    let labels: u16 = buttons
        .iter()
        .map(|b| columns_of(&b.label).saturating_add(scale.marker_columns))
        .sum();
    let gaps = u16::try_from(buttons.len().saturating_sub(1)).unwrap_or(0);
    labels.saturating_add(scale.button_gap.saturating_mul(gaps))
}

#[allow(
    clippy::too_many_arguments,
    reason = "computes unified win-dialog geometry for both draw and mouse hit-testing"
)]
fn layout_for(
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
    let text_lines = body_lines(
        board.elapsed(now),
        moves,
        variant,
        best,
        celebration,
        win,
        unicode,
    );
    let buttons = main_buttons(focus);
    let title = t("common.dialog.win_title");
    let reason = reason_text(win);
    let footer = footer_text(celebration, win, focus, unicode);
    let animating = win.is_animating(celebration);

    let resolved = size.fit(|scale| {
        let min_inner = buttons_width(&buttons, scale.dialog)
            .max(mute_row_wanted_width(win, scale.dialog.marker_columns))
            .max(columns_of(&title).saturating_add(2))
            .max(scale.dialog.min_columns);
        min_inner.saturating_add(scale.dialog.chrome_columns) <= area.width
    });
    let scale = resolved.scale().dialog;
    let widest_body = text_lines
        .iter()
        .map(|l| columns_of(l))
        .max()
        .unwrap_or(0)
        .min(scale.max_text_columns);
    let skip_width = if animating {
        columns_of(&skip_label()).saturating_add(scale.marker_columns)
    } else {
        0
    };
    let footer_target = max_footer_width(celebration, win, unicode)
        .min(area.width.saturating_sub(scale.chrome_columns));
    let wanted_inner = widest_body
        .max(buttons_width(&buttons, scale))
        .max(slider_wanted_width())
        .max(mute_row_wanted_width(win, scale.marker_columns))
        .max(skip_width)
        .max(footer_target)
        .max(columns_of(&title).saturating_add(2))
        .max(scale.min_columns);
    let wanted = wanted_inner
        .saturating_add(scale.chrome_columns)
        .min(area.width);
    let text_width = wanted.saturating_sub(scale.chrome_columns).max(1);
    let text_rows: u16 = text_lines
        .iter()
        .map(|l| dialog::wrapped_rows(l, text_width))
        .sum();
    let skip_rows = u16::from(animating);
    let reason_rows = reason
        .as_ref()
        .map_or(0, |text| dialog::wrapped_rows(text, text_width));
    let footer_rows = dialog::wrapped_rows(&footer, text_width);
    let body_rows = text_rows + 1 + 1 + 1 + skip_rows + reason_rows + footer_rows;

    let geometry = dialog::boxed_for(area, wanted, body_rows, &buttons, resolved);
    let inner = geometry.body.inner(Margin::new(1, 0));
    let mut y = inner.y;
    let text_rect = Rect::new(inner.x, y, inner.width, text_rows).intersection(geometry.body);
    y = y.saturating_add(text_rows + 1);
    let slider_rect = Rect::new(inner.x, y, inner.width, 1).intersection(geometry.body);
    y = y.saturating_add(1);
    let mute_row_rect = Rect::new(inner.x, y, inner.width, 1).intersection(geometry.body);
    let mute_rects = centered_button_rects(
        mute_row_rect,
        &[
            (mute_now_label(win), focus == MUTE_NOW),
            (mute_always_label(win), focus == MUTE_ALWAYS),
        ],
        scale.marker_columns,
        MUTE_BUTTON_GAP,
    );
    y = y.saturating_add(1);
    let skip_rect = if animating {
        let row = Rect::new(inner.x, y, inner.width, 1).intersection(geometry.body);
        y = y.saturating_add(1);
        centered_button_rects(
            row,
            &[(skip_label(), focus == SKIP)],
            scale.marker_columns,
            0,
        )
        .into_iter()
        .next()
    } else {
        None
    };
    let reason_rect = if reason_rows > 0 {
        let rect = Rect::new(inner.x, y, inner.width, reason_rows).intersection(geometry.body);
        y = y.saturating_add(reason_rows);
        Some(rect)
    } else {
        None
    };
    let footer_rect = Rect::new(inner.x, y, inner.width, footer_rows).intersection(geometry.body);

    WinLayout {
        geometry,
        text_lines,
        text_rect,
        slider_rect,
        mute_now_rect: mute_rects.first().copied().unwrap_or_default(),
        mute_always_rect: mute_rects.get(1).copied().unwrap_or_default(),
        skip_rect,
        reason_rect,
        footer_rect,
        footer,
        reason,
    }
}

/// Outer box and main button geometry for the win screen.
pub(super) fn geometry_for(
    area: Rect,
    board: &BoardScreen,
    now: Instant,
    modal: &Modal,
    size: InterfaceSize,
) -> Geometry {
    let Modal::Win {
        focus,
        best,
        celebration,
        win,
    } = modal
    else {
        return Geometry {
            frame: Rect::default(),
            body: Rect::default(),
            buttons: Vec::new(),
        };
    };
    layout_for(
        area,
        board,
        now,
        *focus,
        *best,
        *celebration,
        win,
        true,
        size,
    )
    .geometry
}

/// Focused control target name and optional index for `dev` snapshots.
#[cfg(feature = "dev")]
pub(super) fn dev_focus(focus: usize) -> (&'static str, Option<usize>) {
    const NAMES: [&str; 7] = [
        "new_game",
        "same_seed",
        "menu",
        "skip",
        "win_volume",
        "mute_now",
        "mute_always",
    ];
    (NAMES.get(focus).copied().unwrap_or("menu"), Some(focus))
}

/// Draws the win dialog over `area`.
pub(super) fn draw(
    frame: &mut Frame,
    area: Rect,
    board: &BoardScreen,
    modal: &Modal,
    ctx: &ViewCtx<'_>,
) {
    let Modal::Win {
        focus,
        best,
        celebration,
        win,
    } = modal
    else {
        return;
    };
    let layout = layout_for(
        area,
        board,
        ctx.now,
        *focus,
        *best,
        *celebration,
        win,
        ctx.glyphs.unicode,
        ctx.settings.interface_size,
    );
    dialog::draw_box(frame, &layout.geometry, &t("common.dialog.win_title"), ctx);
    dialog::draw_lines(frame, layout.text_rect, &layout.text_lines, ctx);
    draw_slider_row(frame, layout.slider_rect, win, *focus == WIN_SLIDER, ctx);
    let mute_now = Button {
        label: mute_now_label(win),
        focused: *focus == MUTE_NOW,
    };
    let mute_always = Button {
        label: mute_always_label(win),
        focused: *focus == MUTE_ALWAYS,
    };
    draw_inline_button(
        frame,
        layout.mute_now_rect,
        &mute_now,
        win.can_mute_now(),
        ctx,
    );
    draw_inline_button(
        frame,
        layout.mute_always_rect,
        &mute_always,
        win.sound_controls_active(),
        ctx,
    );
    if let Some(skip_rect) = layout.skip_rect {
        let skip = Button {
            label: skip_label(),
            focused: *focus == SKIP,
        };
        draw_inline_button(frame, skip_rect, &skip, true, ctx);
    }
    if let (Some(rect), Some(reason)) = (layout.reason_rect, &layout.reason) {
        draw_muted_wrapped(frame, rect, reason, ctx);
    }
    draw_muted_wrapped(frame, layout.footer_rect, &layout.footer, ctx);
    dialog::draw_buttons(frame, &layout.geometry, &main_buttons(*focus), ctx);
}

fn press_main(index: usize) -> Effect {
    match index {
        NEW_GAME => Effect::Goto(Screen::GameSelect),
        SAME_SEED => Effect::SameSeed,
        _ => Effect::Goto(Screen::MainMenu),
    }
}

fn press_focused(
    celebration: CelebrationId,
    focus: &mut usize,
    win: &mut WinState,
) -> Option<Effect> {
    match *focus {
        NEW_GAME | SAME_SEED | MENU => Some(press_main(*focus)),
        SKIP => {
            win.skip(celebration, focus);
            None
        }
        MUTE_NOW => {
            win.mute_now(celebration, focus);
            None
        }
        MUTE_ALWAYS => {
            win.toggle_always(celebration, focus);
            None
        }
        _ => None,
    }
}

/// Handles a key press while the win dialog is open.
pub(super) fn handle(modal: &mut Modal, key: &KeyEvent, action: Option<Action>) -> Option<Effect> {
    let Modal::Win {
        focus,
        celebration,
        win,
        ..
    } = modal
    else {
        return None;
    };
    let celebration = *celebration;
    win.repair_focus(celebration, focus);
    if handle_shortcuts(celebration, focus, win, key, action) {
        return None;
    }
    if handle_slider_key(celebration, focus, win, key, action) {
        return None;
    }
    let action = action?;
    if let Some(forward) = tab_forward(action) {
        win.step_focus(celebration, focus, forward);
        return None;
    }
    match action {
        Action::Left | Action::Up => win.step_focus(celebration, focus, false),
        Action::Right | Action::Down => win.step_focus(celebration, focus, true),
        Action::Select => return press_focused(celebration, focus, win),
        Action::Back => {
            if win.is_animating(celebration) {
                win.skip(celebration, focus);
            } else {
                return Some(Effect::None);
            }
        }
        _ => {}
    }
    None
}

/// Handles a mouse event while the win dialog is open.
pub(super) fn handle_mouse(
    area: Rect,
    board: &BoardScreen,
    now: Instant,
    modal: &mut Modal,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    let Modal::Win {
        focus,
        best,
        celebration,
        win,
    } = modal
    else {
        return None;
    };
    let (best, celebration) = (*best, *celebration);
    win.repair_focus(celebration, focus);
    let layout = layout_for(area, board, now, *focus, best, celebration, win, true, size);
    let controls = ControlRects {
        slider: layout.slider_rect,
        mute_now: layout.mute_now_rect,
        mute_always: layout.mute_always_rect,
        skip: layout.skip_rect,
    };
    if handle_mouse_controls(celebration, focus, win, &controls, event) {
        return None;
    }
    let cell = crate::mouse::left_press(event)?;
    let index = dialog::button_at(&layout.geometry, cell)?;
    Some(press_main(index))
}
