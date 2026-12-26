//! The `t` key of the settings scope: it cycles Timbre from any Sound row and leaves focus.

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField};
use super::super::tabs::Tab;
use super::{focus_in_tab, open_settings};

#[test]
fn t_takes_the_next_timbre_from_every_sound_row_and_keeps_the_focus() {
    for field in Tab::Sound.fields() {
        let mut h = open_settings();
        focus_in_tab(&mut h, Tab::Sound, *field);
        let focus = h.app.settings_focus();
        let before = h.app.settings().sound_style.clone();
        h.type_char('t');
        assert_ne!(h.app.settings().sound_style, before, "{field:?}");
        assert_eq!(h.app.settings_focus(), focus, "{field:?}");
        assert_eq!(
            h.storage
                .borrow()
                .settings
                .as_ref()
                .map(|saved| saved.sound_style.clone()),
            Some(h.app.settings().sound_style.clone())
        );
    }
}

#[test]
fn t_on_another_tab_does_nothing() {
    for tab in [
        Tab::Popular,
        Tab::Cards,
        Tab::Display,
        Tab::Gameplay,
        Tab::Rules,
        Tab::System,
    ] {
        let mut h = open_settings();
        let field = tab.fields()[0];
        focus_in_tab(&mut h, tab, field);
        let focus = h.app.settings_focus();
        let before = h.app.settings().clone();
        h.type_char('t');
        assert_eq!(*h.app.settings(), before, "{tab:?}");
        assert_eq!(h.app.settings_focus(), focus, "{tab:?}");
    }
}

#[test]
fn typing_t_into_a_number_field_is_left_to_the_field() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    let before = h.app.settings().sound_style.clone();
    h.type_char('1');
    h.type_char('t');
    assert_eq!(h.app.settings().sound_style, before);
    assert!(h.text().contains("[1t_]"), "{}", h.text());
    h.press(KeyCode::Esc);
    assert_eq!(h.app.settings().sound_style, before);
}
