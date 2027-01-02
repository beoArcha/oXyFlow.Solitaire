//! The modal layer: opening a window over the screen, the win celebration, the rules window and
//! closing the modal again.

use super::super::{App, Modal};
use crate::audio::{AudioChannel, SoundCue};
use crate::celebration::{self, CelebrationId};
use crate::widgets::overlay::dock::DockState;
use crate::widgets::overlay::{
    self, HelpTab, HelpWindow, HowToPlay, RulesContext, TextDialog, WinState,
};

impl App {
    pub(in crate::app) fn push_alert(&mut self, modal: Modal) {
        let takes_keys = self.modal_takes_keys();
        if self.overlays.queue_unless_free(&modal, takes_keys) {
            self.open_modal(modal);
        }
    }

    pub(in crate::app) fn show_next_alert(&mut self) {
        let takes_keys = self.modal_takes_keys();
        if let Some(modal) = self.overlays.take_next_alert(takes_keys) {
            self.open_modal(modal);
        }
    }

    pub(in crate::app) fn open_modal(&mut self, modal: Modal) {
        self.open_modal_with(modal, None);
    }

    /// Opens the real win screen for `celebration` without picking a win, reading personal bests
    /// or playing queued board cues.
    #[cfg(feature = "dev")]
    pub(in crate::app) fn open_win_celebration(&mut self, celebration: CelebrationId) {
        let modal = Modal::win(self.screens.board.win_summary(self.now));
        self.open_modal_with(modal, Some(celebration));
    }

    fn open_modal_with(&mut self, modal: Modal, forced: Option<CelebrationId>) {
        let mut modal = if forced.is_some() {
            modal
        } else {
            self.with_personal_best(modal)
        };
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
        let modal = self.with_win_celebration(modal, forced);
        self.overlays.dock = DockState::default();
        self.screens
            .board
            .set_covered(matches!(modal, Modal::Text(TextDialog::Pause { .. })));

        self.screens.menu.window_opened();
        self.overlays.modal = Some(modal);
        self.settle_player();
        self.sync_clock();
    }

    fn with_win_celebration(&mut self, modal: Modal, forced: Option<CelebrationId>) -> Modal {
        let Modal::Win(mut dialog) = modal else {
            return modal;
        };
        let celebration = match forced {
            Some(id) => id,
            None => {
                self.play_board_cues();
                self.services.pick_celebration(self.settings.win_families())
            }
        };
        self.services.audio.play(SoundCue::Celebration(celebration));
        dialog.celebration = celebration;
        let spec = celebration::spec(celebration);
        dialog.win = WinState::open(
            spec.frames,
            self.now,
            &self.settings,
            self.services.audio.status(),
        )
        .at_pace(spec.pace);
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
        if matches!(self.overlays.modal, Some(Modal::Win(_))) {
            self.services.audio.stop(AudioChannel::WinMusic);
        }
        self.overlays.modal = None;
        self.settle_player();
        self.overlays.dock = DockState::default();
        self.screens.board.set_covered(false);
        self.sync_clock();
    }
}
