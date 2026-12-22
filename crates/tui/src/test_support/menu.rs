//! Opening a menu entry or a settings tab by its id for the tests, through the keys a player
//! presses, so a test follows the program's list instead of a count of key presses.

use ratatui::crossterm::event::KeyCode;

use super::Harness;
use crate::action::Screen;
use crate::screens::main_menu::{MenuItem, move_keys};
use crate::screens::settings::Tab;
use crate::screens::settings::tabs::tab_keys;

impl Harness {
    /// Selects the main menu entry `id` with Down or Up. Fails when the item list does not have the
    /// keys or does not offer the entry, and when the keys do not reach it.
    pub fn focus_menu_entry(&mut self, id: &str) {
        assert_eq!(
            self.app.screen(),
            Screen::MainMenu,
            "the main menu is not shown, so `{id}` cannot be reached"
        );
        let from = self.app.menu_index().unwrap_or_else(|| {
            panic!("the item list does not have the keys, so `{id}` cannot be reached")
        });
        let offered: Vec<MenuItem> = MenuItem::ALL
            .into_iter()
            .filter(|item| item.offered(self.app.has_saved_game()))
            .collect();
        let target = offered
            .iter()
            .position(|item| item.id() == id)
            .unwrap_or_else(|| panic!("the main menu does not offer `{id}`"));
        for key in move_keys(from, target) {
            self.press(key);
        }
        assert_eq!(
            self.app.menu_index(),
            Some(target),
            "the keys did not reach `{id}`"
        );
    }

    /// Opens the main menu entry `id`: selects it and presses Enter.
    pub fn open_menu_entry(&mut self, id: &str) {
        self.focus_menu_entry(id);
        self.press(KeyCode::Enter);
    }

    /// Starts a new game the way a player does: the New game entry, then the first game of the
    /// picker.
    pub fn start_first_game(&mut self) {
        self.open_menu_entry("new_game");
        self.press(KeyCode::Enter);
        self.lines();
    }

    /// Makes the settings tab `id` the open one with `Tab`, wrapping at the last, and fails when
    /// another tab is open afterwards.
    pub fn open_settings_tab(&mut self, id: &str) {
        assert_eq!(
            self.app.screen(),
            Screen::Settings,
            "the settings are not shown, so `{id}` cannot be opened"
        );
        let target = Tab::ALL
            .iter()
            .position(|tab| tab.id() == id)
            .unwrap_or_else(|| panic!("the settings have no `{id}` tab"));
        let from = self.app.settings_focus().0;
        for key in tab_keys(from, target) {
            self.press(key);
        }
        assert_eq!(
            self.app.settings_focus().0,
            target,
            "the tabs did not reach `{id}`"
        );
    }
}
