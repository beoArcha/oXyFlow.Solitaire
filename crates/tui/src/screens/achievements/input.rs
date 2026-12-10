//! Keyboard and mouse input of the achievements screen.

use oxysol_core::achievements::REGISTRY;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};

use super::{AchievementsScreen, Stop};
use crate::action::Nav;
use crate::app::Screen;
use crate::mouse::{contains, left_press, wheel_action};
use crate::screens::Effect;
use crate::screens::focus::tab_forward;
use crate::widgets::scrollbar::{self, Metrics};

impl AchievementsScreen {
    /// Handles a key press mapped to `action`.
    pub fn handle(&mut self, _key: &KeyEvent, action: Option<Nav>) -> Effect {
        if action.and_then(tab_forward).is_some() {
            self.stop = match self.stop {
                Stop::List => Stop::Back,
                Stop::Back => Stop::List,
            };
            return Effect::None;
        }
        let Some(action) = action else {
            return Effect::None;
        };
        match action {
            Nav::Back => return Effect::Goto(Screen::MainMenu),
            Nav::Select => {
                if self.stop == Stop::Back {
                    return Effect::Goto(Screen::MainMenu);
                }
                self.refused = true;
            }
            Nav::Up => self.step(-1),
            Nav::Down => self.step(1),
            Nav::PageUp => self.page_by(true),
            Nav::PageDown => self.page_by(false),
            Nav::Home => self.select(0),
            Nav::End => self.select(REGISTRY.len()),
            Nav::Left
            | Nav::Right
            | Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules => {}
        }
        Effect::None
    }

    /// Handles mouse wheel, scrollbar dragging and clicks on rows or the Back button.
    pub fn handle_mouse(&mut self, event: &MouseEvent) -> Effect {
        if let Some(action) = wheel_action(event) {
            self.step(if action == Nav::Up { -1 } else { 1 });
            return Effect::None;
        }
        let metrics = Metrics {
            total: REGISTRY.len(),
            view: usize::from(self.track.height),
            offset: self.offset,
        };
        if let Some(line) = scrollbar::handle_mouse(event, self.track, metrics, &mut self.drag) {
            self.scroll_to_offset(line);
            return Effect::None;
        }
        let Some(cell) = left_press(event) else {
            return Effect::None;
        };
        if self.back_rect.is_some_and(|rect| contains(rect, cell)) {
            self.stop = Stop::Back;
            return Effect::Goto(Screen::MainMenu);
        }
        if let Some((index, _)) = self.rows.iter().find(|(_, rect)| contains(*rect, cell)) {
            self.select(*index);
        }
        Effect::None
    }
}
