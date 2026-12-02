//! Menu sounds: the cue one input earns in a menu, found by comparing what the player sees before
//! and after the input. The board's own cues come from the board and never pass through here.

use std::mem::{Discriminant, discriminant};

use ratatui::crossterm::event::{KeyEventKind, MouseEventKind};

use super::{App, Modal, Screen};
use crate::audio::SoundCue;
use crate::input::Input;
use crate::screens::Effect;
use crate::settings::{Aids, Settings};
use crate::widgets::overlay;

/// What the player sees of a menu. `focus` is `(view, row)` from the screen; on the main menu a
/// change of view opens or closes a sub-screen, and on Settings the first value is the tab.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Place {
    screen: Screen,
    modal: Option<Discriminant<Modal>>,
    focus: (usize, usize),
    settings: Settings,
    quick: Aids,
}

/// Whether an effect did something: every effect except `None` opens, closes, starts or confirms.
pub(super) fn activates(effect: &Effect) -> bool {
    !matches!(effect, Effect::None)
}

/// One cue for one input: `MenuSelect` when something opened, closed, changed or was activated,
/// `MenuMove` when only the focus moved, and nothing otherwise.
pub(super) fn menu_cue(before: &Place, after: &Place, activated: bool) -> Option<SoundCue> {
    let view_changed = after.screen == Screen::MainMenu && before.focus.0 != after.focus.0;
    let opened = activated
        || view_changed
        || before.screen != after.screen
        || before.modal != after.modal
        || before.settings != after.settings
        || before.quick != after.quick;
    if opened {
        Some(SoundCue::MenuSelect)
    } else if before.focus != after.focus {
        Some(SoundCue::MenuMove)
    } else {
        None
    }
}

impl App {
    /// The place before `input`, when the input reaches a menu: any screen but the board, or the
    /// board under a dialog that takes the keys. Mouse moves and typed text never play a cue.
    pub(super) fn menu_before(&self, input: &Input) -> Option<Place> {
        let reaches_menu = self.screen != Screen::Board || self.modal_takes_keys();
        (reaches_menu && self.is_menu_input(input)).then(|| self.place())
    }

    pub(super) fn play_menu_cue(&mut self, before: &Place, activated: bool) {
        let after = self.place();
        if let Some(cue) = menu_cue(before, &after, activated) {
            self.audio.play(cue);
        }
    }

    fn is_menu_input(&self, input: &Input) -> bool {
        match input {
            Input::Key(key) => key.kind != KeyEventKind::Release && !self.types_text(key),
            Input::Mouse(event) => event.kind != MouseEventKind::Moved,
            Input::Resize(..) | Input::Tick => false,
        }
    }

    fn place(&self) -> Place {
        Place {
            screen: self.screen,
            modal: self.modal.as_ref().map(discriminant),
            focus: self.focus_now(),
            settings: self.settings.clone(),
            quick: self.quick,
        }
    }

    fn focus_now(&self) -> (usize, usize) {
        if let Some(modal) = self.modal.as_ref().filter(|_| self.modal_takes_keys()) {
            return (0, overlay::focus_index(modal));
        }
        match self.screen {
            Screen::MainMenu => self.menu.focus_place(&self.settings.favourites),
            Screen::GameSelect => (0, self.select.focus_row(&self.settings.favourites)),
            Screen::Settings => self.settings_screen.focus_place(),
            Screen::Stats => self.stats.focus_place(),
            Screen::Board => (0, 0),
        }
    }
}
