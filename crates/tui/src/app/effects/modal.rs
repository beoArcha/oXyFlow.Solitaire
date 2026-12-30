//! The modal layer: opening a window over the screen, the win celebration, the rules window and
//! closing the modal again.

use super::super::{App, Modal};
use crate::audio::{AudioChannel, SoundCue};
use crate::celebration;
use crate::widgets::overlay::dock::DockState;
use crate::widgets::overlay::{
    self, HelpTab, HelpWindow, HowToPlay, RulesContext, TextDialog, WinState,
};

impl App {
    pub(in crate::app) fn push_alert(&mut self, modal: Modal) {
        if self.modal.as_ref() == Some(&modal) || self.pending_alerts.contains(&modal) {
            return;
        }
        if !self.modal_takes_keys() && self.pending_alerts.is_empty() {
            self.open_modal(modal);
        } else {
            self.pending_alerts.push_back(modal);
        }
    }

    pub(in crate::app) fn show_next_alert(&mut self) {
        if !self.modal_takes_keys()
            && let Some(modal) = self.pending_alerts.pop_front()
        {
            self.open_modal(modal);
        }
    }

    pub(in crate::app) fn open_modal(&mut self, modal: Modal) {
        let mut modal = self.with_personal_best(modal);
        let scope = self.input_scope();
        if let Modal::Help(help) = &mut modal {
            let waste_key = self.settings.effective_waste_key();
            if help.tab == HelpTab::Keys {
                let context = self.rules_context();
                help.rules =
                    HowToPlay::with_options(context.rules, context.options).reached_from_help();
            }
            help.set_scope(scope);
            help.set_waste_key(waste_key);
            help.set_best_move(self.settings.best_move);
        }
        let modal = self.with_win_celebration(modal);
        self.dock = DockState::default();
        self.screens
            .board
            .set_covered(matches!(modal, Modal::Text(TextDialog::Pause { .. })));

        self.screens.menu.window_opened();
        self.modal = Some(modal);
        self.settle_player();
        self.sync_clock();
    }

    fn with_win_celebration(&mut self, modal: Modal) -> Modal {
        let Modal::Win(mut dialog) = modal else {
            return modal;
        };
        self.play_board_cues();
        let celebration = self.services.pick_celebration(self.settings.win_families());
        self.services.audio.play(SoundCue::Celebration(celebration));
        dialog.celebration = celebration;
        dialog.win = WinState::open(
            celebration::spec(celebration).frames,
            self.now,
            &self.settings,
            self.services.audio.status(),
        );
        Modal::Win(dialog)
    }

    /// The game the Rules page opens on: the focused one in a list of games, even with a game
    /// paused behind it, else the running game.
    fn rules_context(&self) -> RulesContext {
        let options = self.settings.game_options;
        let focused = self
            .screens
            .active(self.screen)
            .focused_family(&self.settings.favourites, &self.settings.folded_families);
        match focused {
            Some(family) => RulesContext::new(family, options),
            None => overlay::rules_context(self.screens.board.session(), options),
        }
    }

    pub(super) fn open_how_to_play(&mut self) {
        let context = self.rules_context();
        let rules = HowToPlay::with_options(context.rules, context.options);
        self.open_modal(Modal::Help(HelpWindow::for_rules(rules)));
    }

    pub(in crate::app) fn close_modal(&mut self) {
        if matches!(self.modal, Some(Modal::Win(_))) {
            self.services.audio.stop(AudioChannel::WinMusic);
        }
        self.modal = None;
        self.settle_player();
        self.dock = DockState::default();
        self.screens.board.set_covered(false);
        self.sync_clock();
    }
}
