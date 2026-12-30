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
const SEEK_KEY: &str = "settings.player.seek";

/// What Enter does at `focus`, or `None` where it is refused.
fn enter_key(state: &PlayerWindow, focus: Focus) -> Option<&'static str> {
    let playable = state.has_playable_chosen();
    let play = playable.then_some(PLAY_KEY);
    let Focus::Button(index) = focus else {
        return match focus {
            Focus::Sound => state.available.then_some("settings.footer.toggle"),
            Focus::List if state.chosen_is_playing() => playable.then_some(RESTART_KEY),
            Focus::List => play,
            Focus::Bar
            | Focus::Timbre
            | Focus::Speed
            | Focus::Equalizer
            | Focus::EqBand(_)
            | Focus::Button(_) => None,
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
    key_line_for(state, focus, state.playing.is_some())
}

fn key_line_for(state: &PlayerWindow, focus: Focus, is_playing: bool) -> KeyLine {
    let line = KeyLine::default();
    let line = match focus {
        Focus::List | Focus::Bar if is_playing => {
            line.several(&[Nav::Left, Nav::Right], &t(SEEK_KEY))
        }
        Focus::Timbre | Focus::Equalizer if state.available => {
            line.sideways_and_enter(&t(CHANGE_KEY))
        }
        Focus::Sound | Focus::Speed | Focus::EqBand(_) if state.available => {
            line.several(&[Nav::Left, Nav::Right], &t(CHANGE_KEY))
        }
        Focus::List
        | Focus::Bar
        | Focus::Timbre
        | Focus::Sound
        | Focus::Speed
        | Focus::Equalizer
        | Focus::EqBand(_)
        | Focus::Button(_) => line,
    };
    let line = line.one(Nav::FocusNext, &t(NEXT_FIELD_KEY));
    match enter_key(state, focus) {
        Some(key) => line.one(Nav::Select, &t(key)),
        None => line,
    }
}

/// Columns of the longest key line, so that the box does not change with the focus or playback.
pub(super) fn longest_key_line(state: &PlayerWindow) -> usize {
    (0..Focus::ring(true))
        .flat_map(|place| {
            [false, true].map(|playing| {
                usize::from(key_line_for(state, Focus::at(place, true), playing).width())
            })
        })
        .max()
        .unwrap_or_default()
}
