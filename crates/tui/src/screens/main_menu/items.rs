//! The item list of the main menu: every entry, in the order the menu shows them, and the id a
//! script names one by.

use crate::action::Screen;
use crate::dialog::{DialogRequest, QUIT_PROMPT};
use crate::effect::Effect;
use crate::screens::listed_enum;
#[cfg(any(test, feature = "dev"))]
use ratatui::crossterm::event::KeyCode;

listed_enum! {
    /// One entry of the item list.
    pub enum MenuItem {
        Resume,
        NewGame,
        NewGameFromSeed,
        Stats,
        Achievements,
        Settings,
        HowToPlay,
        Help,
        Quit,
    }
}

pub(crate) const RESUME_KEY: &str = "menu.resume";

impl MenuItem {
    /// The stable id of the entry, in the vocabulary of the board's action names.
    pub const fn id(self) -> &'static str {
        match self {
            MenuItem::Resume => "resume",
            MenuItem::NewGame => "new_game",
            MenuItem::NewGameFromSeed => "new_game_from_seed",
            MenuItem::Stats => "stats",
            MenuItem::Achievements => "achievements",
            MenuItem::Settings => "settings",
            MenuItem::HowToPlay => "how_to_play",
            MenuItem::Help => "help",
            MenuItem::Quit => "quit",
        }
    }

    pub const fn label_key(self) -> &'static str {
        match self {
            MenuItem::Resume => RESUME_KEY,
            MenuItem::NewGame => "common.menu.new_game",
            MenuItem::NewGameFromSeed => "menu.new_game_from_seed",
            MenuItem::Stats => "stats.label",
            MenuItem::Achievements => "menu.achievements",
            MenuItem::Settings => "common.menu.settings",
            MenuItem::HowToPlay => "menu.how_to_play.label",
            MenuItem::Help => "menu.help",
            MenuItem::Quit => "common.menu.quit",
        }
    }

    /// Whether the entry shows only while a game is saved.
    pub const fn resumes(self) -> bool {
        match self {
            MenuItem::Resume => true,
            MenuItem::NewGame
            | MenuItem::NewGameFromSeed
            | MenuItem::Stats
            | MenuItem::Achievements
            | MenuItem::Settings
            | MenuItem::HowToPlay
            | MenuItem::Help
            | MenuItem::Quit => false,
        }
    }

    /// Whether a menu that has a saved game or not offers the entry now: the one rule for the
    /// rows the menu draws, the list the state reports and the count a script presses.
    pub const fn offered(self, has_saved_game: bool) -> bool {
        has_saved_game || !self.resumes()
    }
}

/// The keys that move the item list from the entry at `from` to the entry at `target`: Down below
/// it, Up above it.
#[cfg(any(test, feature = "dev"))]
pub fn move_keys(from: usize, target: usize) -> Vec<KeyCode> {
    let key = if target >= from {
        KeyCode::Down
    } else {
        KeyCode::Up
    };
    vec![key; target.abs_diff(from)]
}

/// The entries the menu offers now, in the order it shows them.
pub(super) fn entries(has_saved_game: bool) -> Vec<MenuItem> {
    MenuItem::ALL
        .into_iter()
        .filter(|item| item.offered(has_saved_game))
        .collect()
}

/// What choosing `item` does: an effect of the application, or the game picker the menu opens
/// itself for "New game from seed".
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Activation {
    Effect(Box<Effect>),
    GamesBeforeSeed,
}

pub(super) fn activation(item: MenuItem) -> Activation {
    match item {
        MenuItem::Resume => Activation::Effect(Box::new(Effect::Resume)),
        MenuItem::NewGame => Activation::Effect(Box::new(Effect::Goto(Screen::GameSelect))),
        MenuItem::NewGameFromSeed => Activation::GamesBeforeSeed,
        MenuItem::Stats => Activation::Effect(Box::new(Effect::Goto(Screen::Stats))),
        MenuItem::Achievements => Activation::Effect(Box::new(Effect::Goto(Screen::Achievements))),
        MenuItem::Settings => Activation::Effect(Box::new(Effect::Goto(Screen::Settings))),
        MenuItem::HowToPlay => Activation::Effect(Box::new(Effect::HowToPlay)),
        MenuItem::Help => Activation::Effect(Box::new(Effect::Open(DialogRequest::Help))),
        MenuItem::Quit => Activation::Effect(Box::new(Effect::Open(DialogRequest::confirm(
            QUIT_PROMPT,
            Effect::Quit,
        )))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_resume_then_the_entries_the_menu_shows() {
        let ids: Vec<&str> = MenuItem::ALL.iter().map(|item| item.id()).collect();
        assert_eq!(
            ids,
            [
                "resume",
                "new_game",
                "new_game_from_seed",
                "stats",
                "achievements",
                "settings",
                "how_to_play",
                "help",
                "quit"
            ]
        );
    }

    #[test]
    fn every_id_is_unique_and_a_slug() {
        let mut ids: Vec<&str> = MenuItem::ALL.iter().map(|item| item.id()).collect();
        ids.sort_unstable();
        let count = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), count, "two entries share an id");
        for id in ids {
            assert!(
                !id.is_empty()
                    && id
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                    && id.starts_with(|c: char| c.is_ascii_lowercase()),
                "{id} is not a slug"
            );
        }
    }

    #[test]
    fn only_resume_waits_for_a_saved_game() {
        let without: Vec<MenuItem> = entries(false);
        let with: Vec<MenuItem> = entries(true);
        assert_eq!(without, MenuItem::ALL[1..].to_vec());
        assert_eq!(with, MenuItem::ALL.to_vec());
        assert_eq!(
            MenuItem::ALL.iter().filter(|item| item.resumes()).count(),
            1
        );
        for item in MenuItem::ALL {
            assert!(item.offered(true), "{item:?}");
            assert_eq!(item.offered(false), !item.resumes(), "{item:?}");
        }
    }

    #[test]
    fn every_entry_of_the_list_has_an_activation_or_opens_the_picker() {
        for item in MenuItem::ALL {
            let game_picker = matches!(activation(item), Activation::GamesBeforeSeed);
            assert_eq!(game_picker, item == MenuItem::NewGameFromSeed, "{item:?}");
        }
    }
}
