//! Keys pressed with Caps Lock on, as the Windows console and a Unix terminal report them.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Modal, Screen};
use crate::input::Input;
use crate::test_support::Harness;

fn press(h: &mut Harness, letter: char, modifiers: KeyModifiers) {
    h.send(Input::Key(KeyEvent::new(KeyCode::Char(letter), modifiers)));
}
