//! Menu sounds: the cue one input earns in a menu, found by comparing what the player sees before
//! and after the input. The board's own cues come from the board and never pass through here.

use ratatui::crossterm::event::{KeyEventKind, MouseEventKind};

use super::snapshot::{FocusSnapshot, OverlayKind};
use super::{App, Screen};
use crate::audio::SoundCue;
use crate::input::Input;
use crate::screens::Effect;
use crate::settings::{Aids, Settings};

/// What the player sees of a menu: the screen, the open dialog, the focused element, the settings
/// and the aids of the running game. `mode` is the tab on Settings and the stage elsewhere.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Place {
    screen: Screen,
    modal: Option<OverlayKind>,
    mode: Option<String>,
    focus: Option<FocusSnapshot>,
    settings: Settings,
    quick: Aids,
}

/// Whether an effect did something: every effect except `None` opens, closes, starts or confirms.
pub(super) fn activates(effect: &Effect) -> bool {
    !matches!(effect, Effect::None)
}

/// One cue for one input: `MenuSelect` when something opened, closed, changed or was activated,
/// `MenuMove` when only the focus moved (a tab change on Settings counts as a move), and nothing
/// otherwise.
pub(super) fn menu_cue(before: &Place, after: &Place, activated: bool) -> Option<SoundCue> {
    let stage_changed = before.mode != after.mode && after.screen != Screen::Settings;
    let selected = activated
        || stage_changed
        || before.screen != after.screen
        || before.modal != after.modal
        || before.settings != after.settings
        || before.quick != after.quick;
    if selected {
        Some(SoundCue::MenuSelect)
    } else if before.focus != after.focus || before.mode != after.mode {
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

    /// Compares the place after the input with `before` and plays the cue it earns.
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
        let (mode, focus) = self.position();
        Place {
            screen: self.screen,
            modal: self.modal.as_ref().map(OverlayKind::of),
            mode: mode.filter(|_| self.screen != Screen::Board),
            focus,
            settings: self.settings.clone(),
            quick: self.quick,
        }
    }
}
