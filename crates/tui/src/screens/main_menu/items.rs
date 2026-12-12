//! The item list of the main menu: every entry, in the order the menu shows them, and the id a
//! script names one by.

use crate::app::{Modal, Screen};
use crate::screens::Effect;

/// One entry of the item list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Room for every entry of [`MenuItem::ALL`]; one more than the last entry of the chain of
/// [`MenuItem::following`] must be added here too, and the assertion below says when.
const MENU_ITEMS: usize = 9;

impl MenuItem {
    /// Every entry, in the order the menu shows them while a game is saved.
    pub const ALL: [MenuItem; MENU_ITEMS] = chain().0;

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

    /// Localization key of the label.
    pub const fn label_key(self) -> &'static str {
        match self {
            MenuItem::Resume => "menu.resume",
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

    /// Whether the entry is offered only while a game is saved.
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

    /// The entry drawn directly below this one, or `None` below the last.
    const fn following(self) -> Option<MenuItem> {
        match self {
            MenuItem::Resume => Some(MenuItem::NewGame),
            MenuItem::NewGame => Some(MenuItem::NewGameFromSeed),
            MenuItem::NewGameFromSeed => Some(MenuItem::Stats),
            MenuItem::Stats => Some(MenuItem::Achievements),
            MenuItem::Achievements => Some(MenuItem::Settings),
            MenuItem::Settings => Some(MenuItem::HowToPlay),
            MenuItem::HowToPlay => Some(MenuItem::Help),
            MenuItem::Help => Some(MenuItem::Quit),
            MenuItem::Quit => None,
        }
    }
}

/// The chain of [`MenuItem::following`] from the first entry on, and how many entries it holds.
///
/// [`MenuItem::ALL`] is read off this chain, so that an entry cannot exist without a place in the
/// list: a variant reaches `following` (every `match` on it is exhaustive), and the assertions
/// below fail at compile time whether the chain ends before the array is full or runs past it.
const fn chain() -> ([MenuItem; MENU_ITEMS], usize) {
    let mut all = [MenuItem::Resume; MENU_ITEMS];
    let mut count = 0;
    let mut current = MenuItem::Resume;
    while count < MENU_ITEMS {
        all[count] = current;
        count += 1;
        match current.following() {
            Some(next) => current = next,
            None => break,
        }
    }
    (all, count)
}

const _: () = {
    assert!(
        chain().1 == MENU_ITEMS,
        "a menu entry is missing from MenuItem::ALL"
    );
    assert!(
        MenuItem::ALL[MENU_ITEMS - 1].following().is_none(),
        "MenuItem::ALL is shorter than the chain of `following`"
    );
};

/// The entries the menu offers now, in the order it shows them.
pub(super) fn entries(has_saved_game: bool) -> Vec<MenuItem> {
    MenuItem::ALL
        .into_iter()
        .filter(|item| has_saved_game || !item.resumes())
        .collect()
}

/// What choosing `item` does: an effect of the application, or the game picker the menu opens
/// itself for "New game from seed".
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Activation {
    Effect(Effect),
    GamesBeforeSeed,
}

/// The activation of `item`.
pub(super) fn activation(item: MenuItem) -> Activation {
    match item {
        MenuItem::Resume => Activation::Effect(Effect::Resume),
        MenuItem::NewGame => Activation::Effect(Effect::Goto(Screen::GameSelect)),
        MenuItem::NewGameFromSeed => Activation::GamesBeforeSeed,
        MenuItem::Stats => Activation::Effect(Effect::Goto(Screen::Stats)),
        MenuItem::Achievements => Activation::Effect(Effect::Goto(Screen::Achievements)),
        MenuItem::Settings => Activation::Effect(Effect::Goto(Screen::Settings)),
        MenuItem::HowToPlay => Activation::Effect(Effect::HowToPlay),
        MenuItem::Help => Activation::Effect(Effect::Open(Modal::help_for(Screen::MainMenu))),
        MenuItem::Quit => Activation::Effect(Effect::Open(Modal::confirm(
            "board.confirm.quit",
            Effect::Quit,
        ))),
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
    }

    #[test]
    fn every_entry_of_the_list_has_an_activation_or_opens_the_picker() {
        for item in MenuItem::ALL {
            let game_picker = matches!(activation(item), Activation::GamesBeforeSeed);
            assert_eq!(game_picker, item == MenuItem::NewGameFromSeed, "{item:?}");
        }
    }
}
