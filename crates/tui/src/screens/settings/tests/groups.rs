//! Process priority applies and saves at once.

use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::{focus_in_tab, open_settings};

#[test]
fn process_priority_applies_and_saves_at_once() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::System, Field::Priority);
    let before = h.app.settings().process_priority;
    h.press(KeyCode::Right);
    let after = h.app.settings().process_priority;
    assert_ne!(after, before);
    assert_eq!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.process_priority),
        Some(after)
    );
}
