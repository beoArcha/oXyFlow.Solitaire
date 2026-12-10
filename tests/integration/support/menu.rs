//! Steps into the menus by name instead of by a count of key presses.
//!
//! The order of the entries lives here, as in `oxysol-tui`, because the menus keep their own list
//! private: a new entry is one row in [`MAIN_MENU_ENTRIES`] or [`SETTINGS_TABS`], and no test that
//! walks a menu has to know how many key presses reach it.

use oxysol_tui::crossterm::event::KeyCode;

use super::app::TestApp;

/// The main menu without a saved game, in the order it shows its entries, as localization keys.
pub(crate) const MAIN_MENU_ENTRIES: [&str; 8] = [
    "common.menu.new_game",
    "menu.new_game_from_seed",
    "stats.label",
    "menu.achievements",
    "common.menu.settings",
    "menu.how_to_play.label",
    "menu.help",
    "common.menu.quit",
];

/// The settings tabs left to right, as localization keys.
pub(crate) const SETTINGS_TABS: [&str; 5] = [
    "settings.tab.popular",
    "settings.tab.cards",
    "settings.tab.screen",
    "settings.tab.sound",
    "settings.tab.gameplay",
];

/// Presses Down until the entry named `name` is selected, then opens it. The menu must be on its
/// first entry and show no saved game.
pub(crate) fn open_main_menu(app: &mut TestApp, name: &str) {
    let steps = steps_to(&MAIN_MENU_ENTRIES, name);
    for _ in 0..steps {
        app.press(KeyCode::Down);
    }
    app.press(KeyCode::Enter);
}

/// Presses Tab until the settings tab named `name` is active. The screen must be on its first tab.
pub(crate) fn open_settings_tab(app: &mut TestApp, name: &str) {
    let steps = steps_to(&SETTINGS_TABS, name);
    for _ in 0..steps {
        app.press(KeyCode::Tab);
    }
}

fn steps_to(entries: &[&str], name: &str) -> usize {
    entries
        .iter()
        .position(|entry| *entry == name)
        .expect("the menu lists the named entry")
}
