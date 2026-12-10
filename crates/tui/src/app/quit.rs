//! The quit question Ctrl+C opens (P8-52): a layer above every screen and window that builds the
//! confirm dialog only while it is open, so the state below it is never touched. Under the size
//! notice it is drawn as lines inside the notice instead of a dialog (P7-74).

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent};

use super::{App, Modal};
use crate::action::{Action, Nav};
use crate::input::{action_for_overlay_key, without_caps_lock};
use crate::mouse::{contains, left_press};
use crate::screens::Effect;
use crate::widgets::overlay;
use crate::widgets::overlay::TextDialog;
use crate::widgets::too_small;

pub(super) use crate::widgets::too_small::QUIT_PROMPT;

/// The index of the "No" button, which closes the question and goes back to the state before.
pub(super) const NO: usize = 1;

/// The index of the "Yes" button, which quits.
const YES: usize = 0;

impl App {
    /// The question as the confirm dialog draws and answers it, built for the layer: it is never
    /// stored, so the modal layer below it keeps its own state.
    pub(super) fn quit_question(&self, focus: usize) -> Modal {
        let mut modal = Modal::confirm(QUIT_PROMPT, Effect::Quit);
        if let Modal::Text(TextDialog::Confirm { yes_focused, .. }) = &mut modal {
            *yes_focused = focus == YES;
        }
        modal
    }

    /// Handles a key while the quit question is open: it takes every key, so only its own answers
    /// and Ctrl+C do anything. `n` answers "No" as Esc does.
    pub(super) fn on_quit_key(&mut self, key: KeyEvent) -> Effect {
        if key.kind == KeyEventKind::Release {
            return Effect::None;
        }
        let key = without_caps_lock(key);
        if answers_no(&key) {
            return self.press_quit_button(NO);
        }
        let action = action_for_overlay_key(&key, self.input_scope());
        if action == Some(Action::Nav(Nav::ForceQuit)) {
            return Effect::Quit;
        }
        let Some(focus) = self.quit_asked else {
            return Effect::None;
        };
        let mut modal = self.quit_question(focus);
        let outcome = overlay::handle_for_size(
            &mut modal,
            &key,
            action,
            self.screen_rect(),
            self.settings.interface_size,
        );
        self.follow_quit_focus(&modal);
        self.answer_quit(outcome)
    }

    /// Handles a mouse event while the quit question is open: only a click on one of its buttons
    /// does anything. Under the size notice the buttons are the ones drawn inside the notice.
    pub(super) fn on_quit_mouse(&mut self, event: &MouseEvent) -> Effect {
        let Some(focus) = self.quit_asked else {
            return Effect::None;
        };
        if self.too_small() {
            let Some(cell) = left_press(event) else {
                return Effect::None;
            };
            let buttons = too_small::quit_buttons(self.screen_rect());
            let Some(index) = buttons.iter().position(|rect| contains(*rect, cell)) else {
                return Effect::None;
            };
            return self.press_quit_button(index);
        }
        let mut modal = self.quit_question(focus);
        let outcome = overlay::handle_mouse_for(
            &mut modal,
            self.screen_rect(),
            &self.screens.board,
            self.now,
            event,
            self.settings.interface_size,
        );
        self.follow_quit_focus(&modal);
        self.answer_quit(outcome)
    }

    /// Presses button `index` (0 Yes, 1 No) through the confirm dialog's own Enter path, so a
    /// click and the `n` key answer with the same effects as the dialog.
    fn press_quit_button(&mut self, index: usize) -> Effect {
        let mut modal = self.quit_question(index);
        let outcome = overlay::handle_for_size(
            &mut modal,
            &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            Some(Action::Nav(Nav::Select)),
            self.screen_rect(),
            self.settings.interface_size,
        );
        self.answer_quit(outcome)
    }

    fn follow_quit_focus(&mut self, modal: &Modal) {
        if let Modal::Text(TextDialog::Confirm { yes_focused, .. }) = modal {
            self.quit_asked = Some(if *yes_focused { YES } else { NO });
        }
    }

    /// The answer the question got: "Yes" quits, any other closed answer only clears the layer.
    fn answer_quit(&mut self, outcome: Option<Effect>) -> Effect {
        let Some(effect) = outcome else {
            return Effect::None;
        };
        if effect == Effect::Quit {
            return Effect::Quit;
        }
        self.quit_asked = None;
        self.sync_clock();
        Effect::None
    }
}

/// Whether `key` is `n`, which answers "No" as Esc does.
fn answers_no(key: &KeyEvent) -> bool {
    !key.modifiers.contains(KeyModifiers::CONTROL)
        && matches!(key.code, KeyCode::Char(letter) if letter.eq_ignore_ascii_case(&'n'))
}
