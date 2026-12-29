//! The win screen: celebration animation, Skip, win-sound controls, elapsed time, move count,
//! personal bests, and "New game", "Same seed" or "Menu".

use std::time::Duration;

use oxysol_core::Variant;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::dialog;
#[cfg(any(test, feature = "dev"))]
use super::dialog::Geometry;
use super::win_controls::{
    draw_muted_wrapped, draw_slider_row, handle_mouse_controls, handle_shortcuts,
    handle_slider_key, key_line, mute_always_button, mute_now_button, skip_button, undo_note,
};
use super::win_layout::{WinLayout, layout_for, main_buttons};
use crate::action::{Action, Nav, Screen};
use crate::celebration::{self, CelebrationId, SceneArea};
use crate::effect::Effect;
use crate::i18n::t;
use crate::layout::InterfaceSize;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::{Ground, button};
use crate::widgets::focus::tab_forward;
use crate::widgets::footer::FooterMap;

pub use super::win_sound::WinState;

/// Localization key of the win screen's title.
pub(super) const WIN_TITLE_KEY: &str = "common.dialog.win_title";
pub(super) const SAME_SEED_KEY: &str = "help.overlay.same_seed";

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

/// Whether the time and the move count of the game beat its variant's earlier wins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PersonalBest {
    pub time: bool,
    pub moves: bool,
}

/// What the win screen tells about the won game; `variant` is `None` when no game is open.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WinSummary {
    pub elapsed: Duration,
    pub moves: usize,
    pub variant: Option<Variant>,
}

/// The win screen's state: the focused control, what it tells about the won game, the personal
/// bests the game set, the chosen celebration and the animation and sound state (filled in when the
/// dialog opens).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WinDialog {
    pub focus: usize,
    pub summary: WinSummary,
    pub best: PersonalBest,
    pub celebration: CelebrationId,
    pub win: WinState,
}

/// Outer box and main button geometry for the win screen.
#[cfg(any(test, feature = "dev"))]
pub(super) fn geometry_for(area: Rect, dialog: &WinDialog, size: InterfaceSize) -> Geometry {
    layout_of(area, dialog, size).geometry
}

/// Where the parts of the win screen are.
#[cfg(any(test, feature = "dev"))]
pub(super) fn layout_of(area: Rect, dialog: &WinDialog, size: InterfaceSize) -> WinLayout {
    layout_for(area, dialog, true, size)
}

/// Focused control target name and optional index for `dev` snapshots.
#[cfg(feature = "dev")]
pub(super) fn dev_focus(focus: usize) -> (&'static str, Option<usize>) {
    const NAMES: [&str; MUTE_ALWAYS + 1] = [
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

/// Not part of [`dialog::draw_lines`], whose word wrap drops leading blanks and would shift the
/// picture.
fn draw_picture(frame: &mut Frame, layout: &WinLayout, dialog: &WinDialog, ctx: &ViewCtx<'_>) {
    let lines: Vec<Line> = layout.picture.iter().map(|line| Line::raw(*line)).collect();
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .style(ctx.theme.style(Token::Accent, Token::Surface)),
        layout.picture_rect,
    );
    let areas = celebration::spec(dialog.celebration)
        .areas
        .iter()
        .filter(|area| area.covers(dialog.win.frame));
    color_areas(frame, layout, areas, ctx);
}

fn color_areas<'a>(
    frame: &mut Frame,
    layout: &WinLayout,
    areas: impl Iterator<Item = &'a SceneArea>,
    ctx: &ViewCtx<'_>,
) {
    let place = layout.picture_rect;
    let columns = layout
        .picture
        .first()
        .map_or(0, |line| dialog::columns_of(line));
    let left = place.x + (place.width / 2).saturating_sub(columns / 2);
    for area in areas {
        let cells = Rect {
            x: left + area.cells.x,
            y: place.y + area.cells.y,
            ..area.cells
        };
        frame.buffer_mut().set_style(
            cells.intersection(place),
            ctx.theme.style(area.token, Token::Surface),
        );
    }
}

/// Draws the win dialog over `area` and returns the mouse targets of its key line.
pub(super) fn draw(
    frame: &mut Frame,
    area: Rect,
    dialog: &WinDialog,
    ctx: &ViewCtx<'_>,
) -> FooterMap {
    let WinDialog { focus, win, .. } = dialog;
    let layout = layout_for(
        area,
        dialog,
        ctx.glyphs.unicode,
        ctx.settings.interface_size,
    );
    dialog::draw_box(frame, &layout.geometry, &t(WIN_TITLE_KEY), ctx);
    dialog::draw_lines(frame, layout.text_rect, &layout.text_lines, ctx);
    draw_picture(frame, &layout, dialog, ctx);
    let focus_on = |index: usize| {
        if *focus == index {
            button::Focus::Here
        } else {
            button::Focus::Elsewhere
        }
    };
    let ground = Ground::Window;
    if win.sound_controls_active() {
        draw_slider_row(
            frame,
            layout.controls.slider,
            win,
            *focus == WIN_SLIDER,
            ctx,
        );
        let mute_now = mute_now_button(win);
        let place = layout.controls.mute_now;
        if win.can_mute_now() {
            mute_now.draw(frame, place, focus_on(MUTE_NOW), ground, ctx);
        } else {
            mute_now.draw_unavailable(frame, place, ground, ctx);
        }
        let place = layout.controls.mute_always;
        mute_always_button(win).draw(frame, place, focus_on(MUTE_ALWAYS), ground, ctx);
    }
    if let Some(place) = layout.controls.skip {
        skip_button().draw(frame, place, focus_on(SKIP), ground, ctx);
    }
    if let (Some(rect), Some(reason)) = (layout.reason_rect, &layout.reason) {
        draw_muted_wrapped(frame, rect, reason, ctx);
    }
    dialog::draw_buttons(frame, &layout.geometry, &main_buttons(*focus), ctx);
    if let Some(note) = undo_note(win) {
        draw_muted_wrapped(frame, layout.footer_rect, &note, ctx);
        return FooterMap::default();
    }
    key_line(win, *focus).draw(frame, layout.footer_rect, ground, ctx)
}

fn press_main(index: usize) -> Effect {
    match index {
        NEW_GAME => Effect::Goto(Screen::GameSelect),
        SAME_SEED => Effect::SameSeed,
        _ => Effect::Goto(Screen::MainMenu),
    }
}

fn press_focused(focus: &mut usize, win: &mut WinState) -> Option<Effect> {
    match *focus {
        NEW_GAME | SAME_SEED | MENU => Some(press_main(*focus)),
        SKIP => {
            win.skip(focus);
            None
        }
        MUTE_NOW => {
            win.mute_now(focus);
            None
        }
        MUTE_ALWAYS => {
            win.toggle_always(focus);
            None
        }
        _ => None,
    }
}

/// Handles a key press while the win dialog is open.
pub(super) fn handle(
    dialog: &mut WinDialog,
    key: &KeyEvent,
    action: Option<Action>,
) -> Option<Effect> {
    let WinDialog { focus, win, .. } = dialog;
    win.repair_focus(focus);
    if !matches!(
        action,
        Some(Action::Board(crate::action::BoardCommand::Undo))
    ) {
        win.undo_note = false;
    }
    if handle_shortcuts(focus, win, key, action) {
        return None;
    }
    let nav = action.and_then(Action::nav);
    if handle_slider_key(focus, win, key, nav) {
        return None;
    }
    let nav = nav?;
    if let Some(forward) = tab_forward(nav) {
        win.step_focus(focus, forward);
        return None;
    }
    match nav {
        Nav::Left | Nav::Up => win.step_focus(focus, false),
        Nav::Right | Nav::Down => win.step_focus(focus, true),
        Nav::Select => return press_focused(focus, win),
        Nav::Back => {
            if win.is_animating() {
                win.skip(focus);
            } else {
                return Some(Effect::None);
            }
        }
        Nav::FocusNext
        | Nav::FocusPrevious
        | Nav::Quit
        | Nav::ForceQuit
        | Nav::Help
        | Nav::Rules
        | Nav::PageUp
        | Nav::PageDown
        | Nav::Home
        | Nav::End => {}
    }
    None
}

/// Handles a mouse event while the win dialog is open.
pub(super) fn handle_mouse(
    area: Rect,
    dialog: &mut WinDialog,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    dialog.win.repair_focus(&mut dialog.focus);
    dialog.win.undo_note = false;
    let layout = layout_for(area, dialog, true, size);
    let WinDialog { focus, win, .. } = dialog;
    if handle_mouse_controls(focus, win, &layout.controls, event) {
        return None;
    }
    let cell = crate::mouse::left_press(event)?;
    let index = dialog::button_at(&layout.geometry, cell)?;
    Some(press_main(index))
}
