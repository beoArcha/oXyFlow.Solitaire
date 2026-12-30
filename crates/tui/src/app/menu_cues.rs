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
use super::screen::{ScreenCues, SubviewCues};
use super::{App, Modal};
use crate::action::Screen;
use crate::audio::{AudioChannel, SoundCue};
use crate::input::Input;
use crate::settings::Settings;
use crate::widgets::overlay;
use crate::widgets::overlay::TextDialog;

/// Which dialog is open, as two places compare it: the `Modal` variant and, because the text
/// dialogs share one variant, their own. Two dialogs of one kind are the same place even when
/// their state changed.
type ModalKind = (Discriminant<Modal>, Option<Discriminant<TextDialog>>);

fn modal_kind(modal: &Modal) -> ModalKind {
    let text = match modal {
        Modal::Text(dialog) => Some(discriminant(dialog)),
        Modal::Help(_)
        | Modal::Guide(_)
        | Modal::Moves(_)
        | Modal::Quick(_)
        | Modal::Player(_)
        | Modal::Win(_) => None,
    };
    (discriminant(modal), text)
}

/// What the player sees of a menu. `focus` is `(view, row)` from the screen: on the main menu the
/// view is the open sub-screen, on Settings the tab.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Place {
    screen: Screen,
    cues: ScreenCues,
    modal: Option<ModalKind>,
    win_playing: Option<(bool, bool)>,
    field_open: bool,
    modal_takes_keys: bool,
    focus: (usize, usize),
    settings: Settings,
    sample_playing: bool,
}

/// What an input did that the two places around it do not show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Outcome {
    pub acted: bool,
    pub refused: bool,
}

/// One cue for one input; the first that fits wins. A change of place comes before a change of a
/// value, that before a button, and a button before a move of the focus.
pub(super) fn menu_cue(before: &Place, after: &Place, outcome: Outcome) -> Option<SoundCue> {
    let cue = passage_cue(before, after, outcome.acted)
        .or_else(|| settings_cue(&before.settings, &after.settings))
        .or_else(|| {
            let pressed = outcome.acted || before.win_playing != after.win_playing;
            pressed.then_some(SoundCue::MenuSelect)
        })
        .or_else(|| (before.field_open && !after.field_open).then_some(SoundCue::MenuBack))
        .or_else(|| (before.focus != after.focus).then_some(SoundCue::MenuMove))
        .or_else(|| outcome.refused.then_some(SoundCue::MenuUnavailable));
    if before.sample_playing
        && matches!(
            cue,
            Some(SoundCue::MenuStep(
                AudioChannel::GameMusic | AudioChannel::MenuMusic | AudioChannel::WinMusic
            ))
        )
    {
        return None;
    }
    cue
}

/// The cue of an input that opened or closed something. A button that closes its dialog and acts or
/// changes a setting is a `MenuSelect`, and so is every way into a game. A list that closes
/// because a value was chosen in it leaves the cue to the changed setting.
fn passage_cue(before: &Place, after: &Place, acted: bool) -> Option<SoundCue> {
    if after.modal.is_some() && after.modal != before.modal {
        return Some(SoundCue::MenuOpen);
    }
    let changed = after.settings != before.settings;
    if after.screen != before.screen {
        return Some(after.cues.entry);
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
    match after.cues.subview {
        SubviewCues::Hierarchy if to < from && changed => None,
        SubviewCues::Hierarchy if to < from => Some(SoundCue::MenuBack),
        SubviewCues::Hierarchy | SubviewCues::Tabs if to != from => Some(SoundCue::MenuOpen),
        SubviewCues::Hierarchy | SubviewCues::Tabs | SubviewCues::None => None,
    }
}

impl App {
    /// The place before `input`, when the input reaches a menu: any screen but the board, or the
    /// board under a dialog that takes the keys. Mouse moves, typed text, key releases, resizes,
    /// ticks and inputs on a too-small screen never play a cue.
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
            self.services.audio.play(cue);
        }
    }

    fn take_refused(&mut self) -> bool {
        if self.modal_takes_keys() {
            return self
                .overlays
                .modal
                .as_mut()
                .is_some_and(overlay::take_refused);
        }
        self.active_mut().take_refused()
    }

    fn is_menu_input(&self, input: &Input) -> bool {
        match input {
            Input::Key(key) => key.kind != KeyEventKind::Release && !self.edits_text(key),
            Input::Mouse(event) => event.kind != MouseEventKind::Moved,
            Input::Paste(_) | Input::Resize(..) | Input::Tick => false,
        }
    }

    /// Whether `key` types into the open text field of the screen or deletes from it.
    pub(super) fn edits_text(&self, key: &KeyEvent) -> bool {
        !self.modal_takes_keys()
            && (self.types_text(key) || (self.captures_text() && key.code == KeyCode::Backspace))
    }

    fn place(&self) -> Place {
        let win_playing = match &self.overlays.modal {
            Some(Modal::Win(dialog)) => Some((dialog.win.is_animating(), dialog.win.muted_now)),
            Some(
                Modal::Help(_)
                | Modal::Guide(_)
                | Modal::Moves(_)
                | Modal::Quick(_)
                | Modal::Player(_)
                | Modal::Text(_),
            )
            | None => None,
        };
        let active = self.active();
        let focus = if let Some(modal) = self
            .overlays
            .modal
            .as_ref()
            .filter(|_| self.modal_takes_keys())
        {
            (0, overlay::focus_index(modal))
        } else {
            active.focus_place(&self.settings.favourites, &self.settings.folded_families)
        };
        Place {
            screen: self.screen,
            cues: active.cues(),
            modal: self.overlays.modal.as_ref().map(modal_kind),
            win_playing,
            field_open: active.field_open(),
            modal_takes_keys: self.modal_takes_keys(),
            focus,
            settings: self.settings.clone(),
            sample_playing: self.services.audio.sample_playing(),
        }
    }
}
