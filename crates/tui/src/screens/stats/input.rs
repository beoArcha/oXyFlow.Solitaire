//! Keyboard and mouse handling of the statistics screen: Tab and Shift+Tab move the focus, Up and
//! Down (and Home, End, PgUp, PgDn) move through the list, Enter activates the focused element,
//! `c` copies the seed, `w` and `W` check winnability, Esc goes back; the wheel and scroll bar
//! scroll, a click selects a row or presses a button.

use ratatui::crossterm::event::{KeyEvent, MouseEvent};

use super::list::ListState;
use super::{StatsScreen, Stop};
use crate::action::{Nav, StatsCommand, StatsInput};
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
    pub fn handle(&mut self, _key: &KeyEvent, action: Option<StatsInput>) -> Effect {
        let Some(action) = action else {
            return Effect::None;
        };
        match action {
            StatsInput::Nav(nav) => {
                if let Some(forward) = tab_forward(nav) {
                    self.step_focus(forward);
                    return Effect::None;
                }
                match nav {
                    Nav::Back => return Effect::Goto(Screen::MainMenu),
                    Nav::Select => return self.activate(),
                    Nav::Up => self.move_selection(|list, len| list.step(-1, len)),
                    Nav::Down => self.move_selection(|list, len| list.step(1, len)),
                    Nav::PageUp => self.move_selection(|list, len| list.page_by(true, len)),
                    Nav::PageDown => self.move_selection(|list, len| list.page_by(false, len)),
                    Nav::Home => self.move_selection(|list, len| list.select(0, len)),
                    Nav::End => self.move_selection(|list, len| list.select(len, len)),
                    Nav::Left
                    | Nav::Right
                    | Nav::FocusNext
                    | Nav::FocusPrevious
                    | Nav::Quit
                    | Nav::ForceQuit
                    | Nav::Help
                    | Nav::Rules => {}
                }
            }
            StatsInput::Command(cmd) => match cmd {
                StatsCommand::CopySeed => return self.copy(),
                StatsCommand::CheckWinnable => return self.check(false),
                StatsCommand::CheckAllWinnable => return self.check(true),
            },
        }
        Effect::None
    }

    /// Handles a mouse event: the wheel moves the selection, a click selects a row or presses a
    /// button, which takes the focus.
    pub fn handle_mouse(&mut self, event: &MouseEvent) -> Effect {
        if let Some(action) = wheel_action(event) {
            let delta = if action == Nav::Up { -1 } else { 1 };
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
        if self.running() && self.progress_rect.is_some_and(|rect| contains(rect, cell)) {
            self.stop_requested = true;
            return Effect::None;
        }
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
