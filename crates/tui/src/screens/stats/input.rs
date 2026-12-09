//! Keyboard and mouse handling of the statistics screen: Tab and Shift+Tab move the focus, Up and
//! Down (and Home, End, PgUp, PgDn) move through the list, Enter activates the focused element,
//! `c` copies the seed, `w` and `W` check winnability, Esc goes back; the wheel and scroll bar
//! scroll, a click selects a row or presses a button.

use ratatui::crossterm::event::{KeyEvent, MouseEvent};

use super::list::ListState;
use super::{StatsScreen, Stop};
use crate::action::Action;
use crate::app::Screen;
use crate::mouse::{contains, left_press, wheel_action};
use crate::screens::Effect;
use crate::screens::focus::tab_forward;
use crate::widgets::scrollbar::{self, Metrics};

impl StatsScreen {
    fn move_selection(&mut self, step: impl FnOnce(&mut ListState, usize)) {
        self.stop = Stop::List;
        let before = self.list.selected();
        step(&mut self.list, self.records.len());
        if self.list.selected() != before {
            self.notice = None;
        }
    }

    /// Handles a key press mapped to `action`: Tab and Shift+Tab move the focus, Up and Down (and
    /// Home, End, PgUp, PgDn) move through the list, Enter activates the focused element, `c`
    /// copies the seed, `w` and `W` check winnability, Esc goes back.
    pub fn handle(&mut self, _key: &KeyEvent, action: Option<Action>) -> Effect {
        if let Some(forward) = action.and_then(tab_forward) {
            self.step_focus(forward);
            return Effect::None;
        }
        let Some(action) = action else {
            return Effect::None;
        };
        match action {
            Action::Back => return Effect::Goto(Screen::MainMenu),
            Action::Select => return self.activate(),
            Action::Up => self.move_selection(|list, len| list.step(-1, len)),
            Action::Down => self.move_selection(|list, len| list.step(1, len)),
            Action::PageUp => self.move_selection(|list, len| list.page_by(true, len)),
            Action::PageDown => self.move_selection(|list, len| list.page_by(false, len)),
            Action::Home => self.move_selection(|list, len| list.select(0, len)),
            Action::End => self.move_selection(|list, len| list.select(len, len)),
            Action::CopySeed => return self.copy(),
            Action::CheckWinnable => return self.check(false),
            Action::CheckAllWinnable => return self.check(true),
            Action::Left
            | Action::Right
            | Action::FocusNext
            | Action::FocusPrevious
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
            | Action::RunMore
            | Action::RunLess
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
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen => {}
        }
        Effect::None
    }

    /// Handles a mouse event: the wheel moves the selection, a click selects a row or presses a
    /// button, which takes the focus.
    pub fn handle_mouse(&mut self, event: &MouseEvent) -> Effect {
        if let Some(action) = wheel_action(event) {
            let delta = if action == Action::Up { -1 } else { 1 };
            self.move_selection(|list, len| list.step(delta, len));
            return Effect::None;
        }
        let metrics = Metrics {
            total: self.records.len(),
            view: usize::from(self.track.height),
            offset: self.list.offset(),
        };
        if let Some(line) = scrollbar::handle_mouse(event, self.track, metrics, &mut self.drag) {
            self.move_selection(|list, len| list.scroll_to_offset(line, len));
            return Effect::None;
        }
        let Some(cell) = left_press(event) else {
            return Effect::None;
        };
        if let Some(button) = self
            .buttons
            .iter()
            .find(|(_, area)| contains(*area, cell))
            .map(|(button, _)| *button)
        {
            self.stop = Stop::Button(button);
            return self.press(button);
        }
        if let Some(index) = self
            .rows
            .iter()
            .find(|(_, area)| contains(*area, cell))
            .map(|(index, _)| *index)
        {
            self.move_selection(|list, len| list.select(index, len));
        }
        Effect::None
    }
}
