//! Steps into the menus by the id of an entry, never by a count of key presses: the position comes
//! from the list the program shows, so a new entry moves the presses and not the name.

use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::screens::main_menu::MenuItem;
#[cfg(feature = "audio")]
use oxysol_tui::screens::settings::Tab;

use super::app::TestApp;

/// Opens the main menu entry `id`, from the first entry of a menu that has or has not a saved game.
pub(crate) fn open_main_menu(app: &mut TestApp, id: &str, has_saved_game: bool) {
    let wanted = format!("the main menu offers `{id}`");
    let position = MenuItem::ALL
        .into_iter()
        .filter(|item| item.offered(has_saved_game))
        .position(|item| item.id() == id)
        .expect(&wanted);
    for _ in 0..position {
        app.press(KeyCode::Down);
    }
    app.press(KeyCode::Enter);
}

/// Makes the settings tab `id` the open one, from the default tab.
#[cfg(feature = "audio")]
pub(crate) fn open_settings_tab(app: &mut TestApp, id: &str) {
    let wanted = format!("the settings have a `{id}` tab");
    let position = Tab::ALL
        .iter()
        .position(|tab| tab.id() == id)
        .expect(&wanted);
    let steps = (position + Tab::ALL.len() - Tab::default().index()) % Tab::ALL.len();
    for _ in 0..steps {
        app.press(KeyCode::Tab);
    }
}
