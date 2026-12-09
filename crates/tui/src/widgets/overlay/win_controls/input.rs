//! Keyboard and mouse handling of the win-screen sound controls and Skip button.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};

use super::super::win::{MUTE_ALWAYS, WIN_SLIDER};
use super::super::win_layout::ControlRects;
use super::super::win_sound::WinState;
use super::labels::slider_text;
use crate::action::Action;
use crate::mouse::{self, contains};
use crate::widgets::sound_row::{self, KeyOutcome, RowOutcome};

pub(in crate::widgets::overlay) fn handle_shortcuts(
    focus: &mut usize,
    win: &mut WinState,
    key: &KeyEvent,
    action: Option<Action>,
) -> bool {
    if !key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('x') => {
                win.mute_now(focus);
                return true;
            }
            KeyCode::Char('X') => {
                win.toggle_always(focus);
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
        Some(
            Action::Up
            | Action::Down
            | Action::Left
            | Action::Right
            | Action::FocusNext
            | Action::FocusPrevious
            | Action::Select
            | Action::Back
            | Action::PageUp
            | Action::PageDown
            | Action::Home
            | Action::End
            | Action::Quit
            | Action::ForceQuit
            | Action::Help
            | Action::Rules
            | Action::Dock
            | Action::DockFocus
            | Action::Guide
            | Action::Moves
            | Action::Options
            | Action::Stock
            | Action::QuickMove
            | Action::WasteQuickMove
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomAuto
            | Action::Undo
            | Action::Redo
            | Action::Hint
            | Action::Winnable
            | Action::Finish
            | Action::Restart
            | Action::NewGame
            | Action::Pause
            | Action::Menu
            | Action::CopySeed
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen
            | Action::CheckWinnable
            | Action::CheckAllWinnable,
        )
        | None => false,
    }
}

pub(in crate::widgets::overlay) fn handle_slider_key(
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
            win.apply_win_channel(focus, next);
            true
        }
        KeyOutcome::Consumed => true,
        KeyOutcome::Ignored | KeyOutcome::StartTyping(_) => false,
    }
}

pub(in crate::widgets::overlay) fn handle_mouse_controls(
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
    if contains(rects.mute_now, cell) {
        win.mute_now(focus);
        return true;
    }
    if contains(rects.mute_always, cell) {
        if win.sound_controls_active() {
            *focus = MUTE_ALWAYS;
        }
        win.toggle_always(focus);
        return true;
    }
    if contains(rects.slider, cell) {
        win.refused = true;
        return true;
    }
    false
}
