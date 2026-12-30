//! The keys of the player window that no button shows, at each place of the focus. They stay out of
//! the line where they would do nothing.

use super::super::CLOSE_KEY;
use super::{Focus, PlayerButton, PlayerWindow};
use crate::action::Nav;
use crate::i18n::t;
use crate::widgets::controls::keys::{KeyLine, NEXT_FIELD_KEY};

pub(super) const PLAY_KEY: &str = "settings.player.play";
pub(super) const RESTART_KEY: &str = "settings.player.restart";
pub(super) const STOP_KEY: &str = "settings.footer.stop";
pub(super) const PREVIOUS_KEY: &str = "settings.player.previous";
pub(super) const NEXT_KEY: &str = "settings.player.next";
const CHANGE_KEY: &str = "settings.footer.change";

/// What Enter does at `focus`, or `None` where it is refused.
fn enter_key(state: &PlayerWindow, focus: Focus) -> Option<&'static str> {
    let playable = state.has_playable_chosen();
    let play = playable.then_some(PLAY_KEY);
    let Focus::Button(index) = focus else {
        return match focus {
            Focus::Sound => state.available.then_some("settings.footer.toggle"),
            Focus::List if state.chosen_is_playing() => playable.then_some(RESTART_KEY),
            Focus::List => play,
            Focus::Timbre | Focus::Button(_) => None,
        };
    };
    match PlayerButton::ALL.get(index)? {
        PlayerButton::Previous => state.has_neighbour(false).then_some(PREVIOUS_KEY),
        PlayerButton::Next => state.has_neighbour(true).then_some(NEXT_KEY),
        PlayerButton::Toggle if state.playing.is_some() => Some(STOP_KEY),
        PlayerButton::Toggle => play,
        PlayerButton::Close => Some(CLOSE_KEY),
    }
}

pub(super) fn key_line(state: &PlayerWindow, focus: Focus) -> KeyLine {
    let line = KeyLine::default();
    let line = match focus {
        Focus::Timbre if state.available => line.sideways_and_enter(&t(CHANGE_KEY)),
        Focus::Sound if state.available => line.several(&[Nav::Left, Nav::Right], &t(CHANGE_KEY)),
        Focus::Timbre | Focus::Sound | Focus::List | Focus::Button(_) => line,
    };
    let line = line.one(Nav::FocusNext, &t(NEXT_FIELD_KEY));
    match enter_key(state, focus) {
        Some(key) => line.one(Nav::Select, &t(key)),
        None => line,
    }
}

/// Columns of the longest key line, so that the box does not change with the focus.
pub(super) fn longest_key_line(state: &PlayerWindow) -> usize {
    (0..Focus::RING)
        .map(|place| usize::from(key_line(state, Focus::at(place)).width()))
        .max()
        .unwrap_or_default()
}
