//! The item list of the main menu: one table row per entry, in the order the menu shows them, and
//! what activating a row does.

use crate::app::{Modal, Screen};
use crate::screens::Effect;

/// What activating an entry does: an effect of the application, or the game picker the menu opens
/// itself for "New game from seed".
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Activation {
    Effect(Effect),
    GamesBeforeSeed,
}

/// One row of the item list.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Entry {
    pub label_key: &'static str,
    /// The row shows the game to resume, and is offered only while a saved game exists.
    pub resumes: bool,
    pub activation: Activation,
}

impl Entry {
    fn new(label_key: &'static str, activation: Activation) -> Self {
        Self {
            label_key,
            resumes: false,
            activation,
        }
    }

    fn resume() -> Self {
        Self {
            label_key: "menu.resume",
            resumes: true,
            activation: Activation::Effect(Effect::Resume),
        }
    }
}

/// The item list, in the order the menu shows it; Resume comes first while a game is saved.
pub(super) fn entries(has_saved_game: bool) -> Vec<Entry> {
    let mut entries = Vec::new();
    if has_saved_game {
        entries.push(Entry::resume());
    }
    entries.extend([
        Entry::new(
            "common.menu.new_game",
            Activation::Effect(Effect::Goto(Screen::GameSelect)),
        ),
        Entry::new("menu.new_game_from_seed", Activation::GamesBeforeSeed),
        Entry::new(
            "stats.label",
            Activation::Effect(Effect::Goto(Screen::Stats)),
        ),
        Entry::new(
            "menu.achievements",
            Activation::Effect(Effect::Goto(Screen::Achievements)),
        ),
        Entry::new(
            "common.menu.settings",
            Activation::Effect(Effect::Goto(Screen::Settings)),
        ),
        Entry::new(
            "menu.how_to_play.label",
            Activation::Effect(Effect::HowToPlay),
        ),
        Entry::new(
            "menu.help",
            Activation::Effect(Effect::Open(Modal::help_for(Screen::MainMenu))),
        ),
        Entry::new(
            "common.menu.quit",
            Activation::Effect(Effect::Open(Modal::confirm(
                "board.confirm.quit",
                Effect::Quit,
            ))),
        ),
    ]);
    entries
}
