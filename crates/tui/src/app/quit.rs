//! The quit question Ctrl+C opens (P8-52): a layer above every screen and window that builds the
//! confirm dialog only while it is open, so the state below it is never touched.

use ratatui::crossterm::event::{KeyEvent, KeyEventKind, MouseEvent};

use super::{App, Modal};
use crate::action::Action;
use crate::input::{action_for_overlay_key, without_caps_lock};
use crate::screens::Effect;
use crate::widgets::overlay;

/// The localization key of the question that asks whether to quit.
pub(super) const QUIT_PROMPT: &str = "board.confirm.quit";

/// The index of the "No" button, which closes the question and goes back to the state before.
pub(super) const NO: usize = 1;

/// The index of the "Yes" button, which quits.
const YES: usize = 0;

impl App {
    /// The question as the confirm dialog draws and answers it, built for the layer: it is never
    /// stored, so the modal layer below it keeps its own state.
    pub(super) fn quit_question(&self, focus: usize) -> Modal {
        let mut modal = Modal::confirm(QUIT_PROMPT, Effect::Quit);
        if let Modal::Confirm { yes_focused, .. } = &mut modal {
            *yes_focused = focus == YES;
        }
        modal
    }

    /// Handles a key while the quit question is open: it takes every key, so only its own answers
    /// and Ctrl+C do anything.
    pub(super) fn on_quit_key(&mut self, key: KeyEvent) -> Effect {
        if key.kind == KeyEventKind::Release {
            return Effect::None;
        }
        let key = without_caps_lock(key);
        let action = action_for_overlay_key(&key, self.input_scope());
        if action == Some(Action::ForceQuit) {
            return Effect::Quit;
        }
        let Some(focus) = self.quit_asked else {
            return Effect::None;
        };
        let mut modal = self.quit_question(focus);
        let rules = overlay::rules_context(&self.board, self.settings.game_options)
            .with_waste_key(self.settings.effective_waste_key());
        let outcome = overlay::handle_for_size(
            &mut modal,
            &key,
            action,
            rules,
            self.screen_rect(),
            self.settings.interface_size,
        );
        self.follow_quit_focus(&modal);
        self.answer_quit(outcome)
    }

    /// Handles a mouse event while the quit question is open: only a click on one of its buttons
    /// does anything.
    pub(super) fn on_quit_mouse(&mut self, event: &MouseEvent) -> Effect {
        let Some(focus) = self.quit_asked else {
            return Effect::None;
        };
        let mut modal = self.quit_question(focus);
        let outcome = overlay::handle_mouse_with_options(
            &mut modal,
            self.screen_rect(),
            &self.board,
            self.settings.game_options,
            self.now,
            event,
            self.settings.interface_size,
        );
        self.follow_quit_focus(&modal);
        self.answer_quit(outcome)
    }

    fn follow_quit_focus(&mut self, modal: &Modal) {
        if let Modal::Confirm { yes_focused, .. } = modal {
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
