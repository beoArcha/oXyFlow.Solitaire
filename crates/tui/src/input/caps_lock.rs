//! Shortcuts that work the same with Caps Lock on.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The letters that mean something else with Shift than without: redeal (`D`), restart (`R`),
/// check every deal of the statistics (`W`) and export the game (`X`).
const SHIFT_LETTERS: [char; 4] = ['D', 'R', 'W', 'X'];

/// `key` as a shortcut, with the case of its letter taken from Shift and not from Caps Lock.
///
/// Windows reports Shift apart from the letter, so Caps Lock has no effect at all. A Unix terminal
/// sends only the letter and crossterm derives Shift from its case, so there Caps Lock still turns
/// the [`SHIFT_LETTERS`] into their Shift form.
pub(crate) fn without_caps_lock(key: KeyEvent) -> KeyEvent {
    let KeyCode::Char(letter) = key.code else {
        return key;
    };
    let upper = letter.to_ascii_uppercase();
    let shifted = key.modifiers.contains(KeyModifiers::SHIFT);
    if shifted && key.modifiers.contains(KeyModifiers::CONTROL) {
        return key;
    }
    let letter = if shifted && SHIFT_LETTERS.contains(&upper) {
        upper
    } else {
        letter.to_ascii_lowercase()
    };
    KeyEvent {
        code: KeyCode::Char(letter),
        ..key
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::{Action, BoardCommand};
    use crate::app::Screen;
    use crate::input::{KEY_TABLE, action_for_key, action_for_key_in};

    fn action(letter: char, modifiers: KeyModifiers) -> Option<Action> {
        action_for_key(&without_caps_lock(KeyEvent::new(
            KeyCode::Char(letter),
            modifiers,
        )))
    }

    fn action_in(letter: char, modifiers: KeyModifiers, screen: Screen) -> Option<Action> {
        action_for_key_in(
            &without_caps_lock(KeyEvent::new(KeyCode::Char(letter), modifiers)),
            screen,
        )
    }

    #[test]
    fn caps_lock_changes_no_shortcut_where_shift_is_reported() {
        let screens = [
            Screen::Board,
            Screen::MainMenu,
            Screen::GameSelect,
            Screen::Settings,
            Screen::Stats,
            Screen::Achievements,
        ];
        for binding in KEY_TABLE.iter() {
            let Some(&screen) = screens
                .iter()
                .find(|&&screen| binding.scope.matches(screen))
            else {
                panic!("no screen for {:?}", binding.action);
            };
            for spec in binding.keys {
                let KeyCode::Char(letter) = spec.code else {
                    continue;
                };
                let modifiers = if letter.is_ascii_uppercase() {
                    spec.modifiers | KeyModifiers::SHIFT
                } else {
                    spec.modifiers
                };
                let swapped = if letter.is_ascii_uppercase() {
                    letter.to_ascii_lowercase()
                } else {
                    letter.to_ascii_uppercase()
                };
                let expected = action_in(letter, modifiers, screen);
                assert!(expected.is_some(), "{letter}");
                assert_eq!(action_in(swapped, modifiers, screen), expected, "{letter}");
            }
        }
    }

    #[test]
    fn caps_lock_on_a_unix_terminal_keeps_the_letters_without_a_shift_form() {
        assert_eq!(
            action('H', KeyModifiers::SHIFT),
            Some(Action::Board(BoardCommand::Hint))
        );
        assert_eq!(
            action('U', KeyModifiers::SHIFT),
            Some(Action::Board(BoardCommand::Undo))
        );
        assert_eq!(
            action('R', KeyModifiers::SHIFT),
            Some(Action::Board(BoardCommand::Restart))
        );
    }

    #[test]
    fn ctrl_shift_c_stays_the_copy_key_of_the_terminal() {
        let both = KeyModifiers::CONTROL | KeyModifiers::SHIFT;
        assert_eq!(action('C', both), None);
    }

    #[test]
    fn every_shift_letter_of_the_key_table_is_listed() {
        for spec in KEY_TABLE.iter().flat_map(|binding| binding.keys) {
            if let KeyCode::Char(letter) = spec.code
                && letter.is_ascii_uppercase()
            {
                assert!(SHIFT_LETTERS.contains(&letter), "{letter}");
            }
        }
    }
}
