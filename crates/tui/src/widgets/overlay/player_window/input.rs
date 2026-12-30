//! Keys and mouse of the player window.

use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;

use super::super::dialog;
use super::view::{list_area, row_areas};
use super::{Focus, PlayerWindow, geometry_for};
use crate::action::{Action, Nav, SettingsCommand};
use crate::effect::Effect;
use crate::layout::InterfaceSize;
use crate::mouse::{self, contains};
use crate::settings::Step;
use crate::widgets::focus::{step, tab_forward};
use crate::widgets::scrollbar;

/// Rows of the list one wheel notch scrolls.
const WHEEL_ROWS: usize = 3;

/// Handles a key while the window is open. `None` keeps it open; `Some(effect)` closes it.
pub(in crate::widgets::overlay) fn handle(
    state: &mut PlayerWindow,
    key: &KeyEvent,
    action: Option<Action>,
    area: Rect,
) -> Option<Effect> {
    let nav = match action? {
        Action::Settings(SettingsCommand::Listen) => {
            state.toggle();
            return None;
        }
        Action::Settings(SettingsCommand::Timbre) => {
            state.step_timbre(Step::Next);
            return None;
        }
        Action::Nav(nav) => nav,
        Action::Settings(
            SettingsCommand::NextTab | SettingsCommand::PrevTab | SettingsCommand::ResetRow,
        )
        | Action::Dock(_)
        | Action::Board(_)
        | Action::GameSelect(_)
        | Action::Menu(_)
        | Action::Stats(_)
        | Action::Work(_) => return None,
    };
    if let Some(forward) = tab_forward(nav) {
        state.walk(forward);
        return None;
    }
    if state.row_key(key, nav) {
        return None;
    }
    let outcome = handle_nav(state, nav, state.metrics(area).view);
    state.reveal(area);
    outcome
}

impl PlayerWindow {
    #[cfg(test)]
    pub(crate) fn focus_place_for_test(&self) -> usize {
        self.focus.place(self.shows_eq_bands())
    }

    fn walk(&mut self, forward: bool) {
        let show_bands = self.shows_eq_bands();
        let next = step(
            self.focus.place(show_bands),
            Focus::ring(show_bands),
            forward,
        );
        self.focus = Focus::at(next, show_bands);
    }
}

fn handle_nav(state: &mut PlayerWindow, nav: Nav, page: usize) -> Option<Effect> {
    match nav {
        Nav::Up => state.skip(false),
        Nav::Down => state.skip(true),
        Nav::Left | Nav::Right if matches!(state.focus, Focus::List | Focus::Bar) => {
            state.seek_by(nav == Nav::Right);
        }
        Nav::PageUp => state.choose(state.chosen.saturating_sub(page)),
        Nav::PageDown => state.choose(state.chosen.saturating_add(page)),
        Nav::Home => state.choose(0),
        Nav::End => state.choose(usize::MAX),
        Nav::Select => return state.select(),
        Nav::Back => return Some(Effect::None),
        Nav::Left
        | Nav::Right
        | Nav::FocusNext
        | Nav::FocusPrevious
        | Nav::Quit
        | Nav::ForceQuit
        | Nav::Help
        | Nav::Rules => {}
    }
    None
}

/// Handles a mouse event: a click on a piece plays it, a click on a button presses it, a click or
/// drag on a row changes it, and the wheel and the scroll bar scroll the list without choosing another piece.
pub(in crate::widgets::overlay) fn handle_mouse_for(
    state: &mut PlayerWindow,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    let show_bands = state.shows_eq_bands();
    let geometry = geometry_for(area, state, size);
    let list = list_area(geometry.body, show_bands);
    let metrics = state.metrics(area);
    let track = scrollbar::track_of(list);
    let was_dragging = state.drag.is_some();
    if let Some(offset) = scrollbar::handle_mouse(event, track, metrics, &mut state.drag) {
        state.first_shown = offset;
        return None;
    }
    if !was_dragging && state.drag.is_some() {
        return None;
    }
    if let Some(turn) = mouse::wheel_action(event) {
        let last = metrics.total.saturating_sub(metrics.view);
        state.first_shown = if turn == Nav::Down {
            metrics.offset.saturating_add(WHEEL_ROWS).min(last)
        } else {
            metrics.offset.saturating_sub(WHEEL_ROWS)
        };
        return None;
    }
    let areas = row_areas(geometry.body, show_bands);
    if state.bar_mouse(areas.position, event) {
        return None;
    }
    let pad = " ".repeat(super::rows::switch_gap_columns(state.sound, true));
    if state.speed_mouse(areas.speed, &pad, event) {
        return None;
    }
    if state.eq_mouse(areas.equalizer, &areas.bands, event) {
        return None;
    }
    if state.row_mouse(areas.timbre, areas.sound, event) {
        return None;
    }
    let cell = mouse::left_press(event)?;
    if let Some(button) = dialog::button_at(&geometry, cell) {
        state.focus = Focus::Button(button);
        let outcome = state.press(button);
        state.reveal(area);
        return outcome;
    }
    let index = metrics.offset + usize::from(cell.1.saturating_sub(list.y));
    if contains(list, cell) && index < metrics.total {
        state.focus = Focus::List;
        state.choose(index);
        state.play_chosen();
    }
    None
}
