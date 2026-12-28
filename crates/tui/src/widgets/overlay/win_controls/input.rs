//! Keyboard and mouse handling of the win-screen sound controls and Skip button.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};
use ratatui::layout::Rect;

use super::super::win::{MUTE_ALWAYS, WIN_SLIDER};
use super::super::win_layout::ControlRects;
use super::super::win_sound::WinState;
use super::labels::slider_text;
use super::{MUTE_ALWAYS_SHORTCUT, MUTE_NOW_SHORTCUT};
use crate::action::{Action, BoardCommand, Nav};
use crate::mouse::{self, contains};
use crate::widgets::sound_row::{self, KeyOutcome, RowOutcome, SoundRow};

pub(in crate::widgets::overlay) fn handle_shortcuts(
    focus: &mut usize,
    win: &mut WinState,
    key: &KeyEvent,
    action: Option<Action>,
) -> bool {
    if !key.modifiers.contains(KeyModifiers::CONTROL) && win.sound_controls_active() {
        match key.code {
            KeyCode::Char(MUTE_NOW_SHORTCUT) => {
                win.mute_now(focus);
                return true;
            }
            KeyCode::Char(MUTE_ALWAYS_SHORTCUT) => {
                win.toggle_always(focus);
                return true;
            }
            _ => {}
        }
    }
    let cmd = match action {
        Some(Action::Board(cmd)) => cmd,
        Some(
            Action::Nav(_)
            | Action::Dock(_)
            | Action::GameSelect(_)
            | Action::Menu(_)
            | Action::Settings(_)
            | Action::Stats(_)
            | Action::Work(_),
        )
        | None => return false,
    };
    match cmd {
        BoardCommand::RunMore if win.sound_controls_active() => {
            win.step_volume(true);
            true
        }
        BoardCommand::RunLess if win.sound_controls_active() => {
            win.step_volume(false);
            true
        }
        BoardCommand::Undo => {
            win.note_undo();
            true
        }
        BoardCommand::Stock
        | BoardCommand::Redeal
        | BoardCommand::QuickMove
        | BoardCommand::WasteQuickMove
        | BoardCommand::ZoomIn
        | BoardCommand::ZoomOut
        | BoardCommand::ZoomAuto
        | BoardCommand::Redo
        | BoardCommand::Hint
        | BoardCommand::BestMove
        | BoardCommand::Winnable
        | BoardCommand::Finish
        | BoardCommand::RunMore
        | BoardCommand::RunLess
        | BoardCommand::RowUp
        | BoardCommand::RowDown
        | BoardCommand::RowStart
        | BoardCommand::RowEnd
        | BoardCommand::Guide
        | BoardCommand::Moves
        | BoardCommand::Options
        | BoardCommand::Restart
        | BoardCommand::NewGame
        | BoardCommand::Pause
        | BoardCommand::Menu
        | BoardCommand::CopySeed
        | BoardCommand::Export => false,
    }
}

pub(in crate::widgets::overlay) fn handle_slider_key(
    focus: &mut usize,
    win: &mut WinState,
    key: &KeyEvent,
    action: Option<Nav>,
) -> bool {
    if *focus != WIN_SLIDER || !win.sound_controls_active() {
        return false;
    }
    match sound_row::handle_key(key, action, win.win_channel, false) {
        KeyOutcome::Changed(next) => {
            win.apply_win_channel(focus, next);
            true
        }
        KeyOutcome::Consumed => true,
        KeyOutcome::Ignored | KeyOutcome::StartTyping(_) => false,
    }
}

/// Places the parts of the volume row on `area`, as the win screen shows them there.
pub(in crate::widgets::overlay) fn record_slider(
    row: &mut SoundRow,
    win: &WinState,
    focus: usize,
    area: Rect,
) {
    row.record(
        &slider_text(win, focus == WIN_SLIDER, true, area.width),
        area,
    );
}

pub(in crate::widgets::overlay) fn handle_mouse_controls(
    focus: &mut usize,
    win: &mut WinState,
    rects: &ControlRects,
    event: &MouseEvent,
) -> bool {
    if win.sound_controls_active() {
        let mut row = std::mem::take(&mut win.sound_row);
        record_slider(&mut row, win, *focus, rects.slider);
        win.sound_row = row;
        if let RowOutcome::Handled { changed, .. } =
            win.sound_row.handle_mouse(event, win.win_channel, false)
        {
            *focus = WIN_SLIDER;
            if let Some(next) = changed {
                win.apply_win_channel(focus, next);
            }
            return true;
        }
    }
    let Some(cell) = mouse::left_press(event) else {
        return false;
    };
    if rects.skip.is_some_and(|rect| contains(rect, cell)) {
        win.skip(focus);
        return true;
    }
    if win.sound_controls_active() && contains(rects.mute_now, cell) {
        win.mute_now(focus);
        return true;
    }
    if win.sound_controls_active() && contains(rects.mute_always, cell) {
        *focus = MUTE_ALWAYS;
        win.toggle_always(focus);
        return true;
    }
    if win.sound_controls_active() && contains(rects.slider, cell) {
        win.refused = true;
        return true;
    }
    false
}
