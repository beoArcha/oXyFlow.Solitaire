//! Menu sounds: the cue one input earns in a menu, found by comparing what the player sees before
//! and after the input. The board's own cues come from the board and never pass through here.

mod changes;
#[cfg(test)]
mod passage_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod tests;

use std::mem::{Discriminant, discriminant};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, MouseEventKind};

use self::changes::settings_cue;
use super::{App, Modal, Screen, SearchCommand};
use crate::audio::SoundCue;
use crate::input::Input;
use crate::screens::Effect;
use crate::settings::Settings;
use crate::widgets::overlay;
use crate::widgets::overlay::TextDialog;

/// Which dialog is open, as two places compare it: the `Modal` variant and, because the six text
/// dialogs share one variant, their own. Two dialogs of one kind are the same place even when
/// their state changed.
type ModalKind = (Discriminant<Modal>, Option<Discriminant<TextDialog>>);

fn modal_kind(modal: &Modal) -> ModalKind {
    let text = match modal {
        Modal::Text(dialog) => Some(discriminant(dialog)),
        Modal::Help(_) | Modal::Guide(_) | Modal::Moves(_) | Modal::Quick(_) | Modal::Win(_) => {
            None
        }
    };
    (discriminant(modal), text)
}

/// What the player sees of a menu. `focus` is `(view, row)` from the screen: on the main menu the
/// view is the open sub-screen, on Settings the tab.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Place {
    screen: Screen,
    modal: Option<ModalKind>,
    win_playing: Option<(bool, bool)>,
    field_open: bool,
    modal_takes_keys: bool,
    focus: (usize, usize),
    settings: Settings,
}

/// What an input did that the two places around it do not show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Outcome {
    pub acted: bool,
    pub refused: bool,
}

/// Whether `effect` does more than change the settings or close a dialog, which are seen in the
/// places, or play a sample, which is heard instead of a cue.
pub(super) fn acts(effect: &Effect) -> bool {
    !matches!(
        effect,
        Effect::None
            | Effect::Apply(_)
            | Effect::Preview(_)
            | Effect::Listen
            | Effect::SearchStep(SearchCommand::Cancel)
    )
}

/// One cue for one input; the first that fits wins. A change of place comes before a change of a
/// value, that before a button, and a button before a move of the focus.
pub(super) fn menu_cue(before: &Place, after: &Place, outcome: Outcome) -> Option<SoundCue> {
    passage_cue(before, after, outcome.acted)
        .or_else(|| settings_cue(&before.settings, &after.settings))
        .or_else(|| {
            let pressed = outcome.acted || before.win_playing != after.win_playing;
            pressed.then_some(SoundCue::MenuSelect)
        })
        .or_else(|| (before.field_open && !after.field_open).then_some(SoundCue::MenuBack))
        .or_else(|| (before.focus != after.focus).then_some(SoundCue::MenuMove))
        .or_else(|| outcome.refused.then_some(SoundCue::MenuUnavailable))
}

/// The cue of an input that opened or closed something. A button that closes its dialog and acts or
/// changes a setting is a `MenuSelect`, and so is every way into a game. A list that closes because a
/// value was chosen in it leaves the cue to the changed setting.
fn passage_cue(before: &Place, after: &Place, acted: bool) -> Option<SoundCue> {
    if after.modal.is_some() && after.modal != before.modal {
        return Some(SoundCue::MenuOpen);
    }
    let changed = after.settings != before.settings;
    if after.screen != before.screen {
        return Some(match after.screen {
            Screen::MainMenu => SoundCue::MenuBack,
            Screen::Board => SoundCue::MenuSelect,
            Screen::GameSelect | Screen::Settings | Screen::Stats => SoundCue::MenuOpen,
        });
    }
    if after.modal != before.modal {
        return Some(if acted || changed {
            SoundCue::MenuSelect
        } else {
            SoundCue::MenuBack
        });
    }
    if after.modal_takes_keys != before.modal_takes_keys {
        return None;
    }
    let (from, to) = (before.focus.0, after.focus.0);
    match after.screen {
        Screen::MainMenu if to < from && changed => None,
        Screen::MainMenu if to < from => Some(SoundCue::MenuBack),
        Screen::MainMenu | Screen::Settings if to != from => Some(SoundCue::MenuOpen),
        Screen::MainMenu
        | Screen::Settings
        | Screen::Board
        | Screen::GameSelect
        | Screen::Stats => None,
    }
}

impl App {
    /// The place before `input`, when the input reaches a menu: any screen but the board, or the
    /// board under a dialog that takes the keys. Mouse moves and typed text never play a cue.
    pub(super) fn menu_before(&self, input: &Input) -> Option<Place> {
        let reaches_menu = self.screen != Screen::Board || self.modal_takes_keys();
        (reaches_menu && !self.too_small() && self.is_menu_input(input)).then(|| self.place())
    }

    pub(super) fn play_menu_cue(&mut self, before: &Place, acted: bool) {
        let outcome = Outcome {
            acted,
            refused: self.take_refused(),
        };
        if let Some(cue) = menu_cue(before, &self.place(), outcome) {
            self.audio.play(cue);
        }
    }

    fn take_refused(&mut self) -> bool {
        if self.modal_takes_keys() {
            return self.modal.as_mut().is_some_and(overlay::take_refused);
        }
        match self.screen {
            Screen::MainMenu => self.menu.take_refused(),
            Screen::Settings => self.settings_screen.take_refused(),
            Screen::Stats => self.stats.take_refused(),
            Screen::GameSelect | Screen::Board => false,
        }
    }

    fn is_menu_input(&self, input: &Input) -> bool {
        match input {
            Input::Key(key) => key.kind != KeyEventKind::Release && !self.edits_text(key),
            Input::Mouse(event) => event.kind != MouseEventKind::Moved,
            Input::Resize(..) | Input::Tick => false,
        }
    }

    /// Whether `key` types into the open text field of the screen or deletes from it.
    pub(super) fn edits_text(&self, key: &KeyEvent) -> bool {
        !self.modal_takes_keys()
            && (self.types_text(key) || (self.captures_text() && key.code == KeyCode::Backspace))
    }

    fn place(&self) -> Place {
        let win_playing = match &self.modal {
            Some(Modal::Win(dialog)) => Some((dialog.win.is_animating(), dialog.win.muted_now)),
            Some(Modal::Help(_) | Modal::Guide(_) | Modal::Moves(_) | Modal::Quick(_))
            | Some(Modal::Text(_))
            | None => None,
        };
        Place {
            screen: self.screen,
            modal: self.modal.as_ref().map(modal_kind),
            win_playing,
            field_open: self.field_open(),
            modal_takes_keys: self.modal_takes_keys(),
            focus: self.focus_now(),
            settings: self.settings.clone(),
        }
    }

    /// Whether a field that Esc closes is open: the search of a game list or a typed sound level.
    fn field_open(&self) -> bool {
        match self.screen {
            Screen::MainMenu => self.menu.searching_games(),
            Screen::GameSelect => self.select.searching(),
            Screen::Settings => self.settings_screen.captures_text(),
            Screen::Stats | Screen::Board => false,
        }
    }

    fn focus_now(&self) -> (usize, usize) {
        if let Some(modal) = self.modal.as_ref().filter(|_| self.modal_takes_keys()) {
            return (0, overlay::focus_index(modal));
        }
        match self.screen {
            Screen::MainMenu => self
                .menu
                .focus_place(&self.settings.favourites, &self.settings.folded_families),
            Screen::GameSelect => (
                0,
                self.select
                    .focus_row(&self.settings.favourites, &self.settings.folded_families),
            ),
            Screen::Settings => self.settings_screen.focus_place(),
            Screen::Stats => self.stats.focus_place(),
            Screen::Board => (0, 0),
        }
    }
}
