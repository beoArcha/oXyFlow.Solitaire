//! How the seed screen reacts to keys and clicks on each of its pages.

use ratatui::crossterm::event::{KeyEvent, MouseEvent, MouseEventKind};

use super::{CHOICES, Choice, Outcome, Page, SeedScreen};
use crate::action::Nav;
use crate::mouse::wheel_action;
use crate::screens::main_menu::seed::SeedField;
use crate::screens::main_menu::seed_levels;
use oxysol_core::GameOptions;

impl SeedScreen {
    /// Handles a key press mapped to `action` on the current page. `options` are the game options of
    /// the settings, which decide whether the levels are offered.
    pub fn handle(&mut self, key: &KeyEvent, action: Option<Nav>, options: GameOptions) -> Outcome {
        self.notice = None;
        match &mut self.page {
            Page::Typing(field) => {
                let step = field.handle_key(key, action);
                self.after_field(step)
            }
            Page::Options => {
                let Some(action) = action else {
                    return Outcome::Stay;
                };
                match self.list.on_action(action, CHOICES.len()) {
                    Some(index) => self.choose(index, options),
                    None => Outcome::Stay,
                }
            }
            Page::Played => {
                let Some(action) = action else {
                    return Outcome::Stay;
                };
                match self.list.on_action(action, self.played.len()) {
                    Some(index) => self.start_played(index),
                    None => Outcome::Stay,
                }
            }
            Page::Levels(entries) => {
                let Some(action) = action else {
                    return Outcome::Stay;
                };
                match self.list.on_action(action, entries.len()) {
                    Some(index) => self.start_level(index),
                    None => Outcome::Stay,
                }
            }
        }
    }

    /// Handles a mouse event: a click on a row chooses it, a click on a button presses it.
    pub fn handle_mouse(&mut self, event: &MouseEvent, options: GameOptions) -> Outcome {
        if matches!(event.kind, MouseEventKind::Down(_)) || wheel_action(event).is_some() {
            self.notice = None;
        }
        match &mut self.page {
            Page::Typing(field) => {
                let step = field.handle_mouse(event);
                self.after_field(step)
            }
            Page::Options => match self.list.on_mouse(event, CHOICES.len()) {
                Some(index) => self.choose(index, options),
                None => Outcome::Stay,
            },
            Page::Played => match self.list.on_mouse(event, self.played.len()) {
                Some(index) => self.start_played(index),
                None => Outcome::Stay,
            },
            Page::Levels(entries) => {
                let count = entries.len();
                match self.list.on_mouse(event, count) {
                    Some(index) => self.start_level(index),
                    None => Outcome::Stay,
                }
            }
        }
    }

    fn choose(&mut self, index: usize, options: GameOptions) -> Outcome {
        match CHOICES.get(index) {
            Some(Choice::Type) => self.show(Page::Typing(SeedField::default())),
            Some(Choice::Played) => self.show_played(),
            Some(Choice::Random) => return self.random_replay(),
            Some(Choice::Levels) => match self.levels_refusal(options) {
                Some(notice) => self.refuse(notice),
                None => {
                    let entries = seed_levels::entries(self.variant, self.lookup);
                    self.show(Page::Levels(entries));
                }
            },
            None => {}
        }
        Outcome::Stay
    }
}
