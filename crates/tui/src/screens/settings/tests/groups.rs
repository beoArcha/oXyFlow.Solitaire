//! Process priority keeps preview-and-confirm.

use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::{focus_in_tab, open_settings};

#[test]
fn process_priority_previews_and_waits_for_confirmation() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::System, Field::Priority);
    let before = h.app.settings().process_priority;
    h.press(KeyCode::Right);
    assert_ne!(h.app.settings().process_priority, before);
    assert_eq!(h.storage.borrow().settings, None);
}
