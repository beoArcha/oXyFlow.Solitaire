//! The modal layer: opening a window over the screen, the win celebration, the rules window and
//! closing the modal again.

use super::super::{App, Modal, Screen};
use crate::audio::{AudioChannel, SoundCue};
use crate::celebration;
use crate::widgets::overlay::dock::DockState;
use crate::widgets::overlay::{self, HelpTab, HelpWindow, HowToPlay, TextDialog, WinState};

impl App {
    pub(in crate::app) fn open_modal(&mut self, modal: Modal) {
        let mut modal = self.with_personal_best(modal);
        let scope = self.input_scope();
        if let Modal::Help(help) = &mut modal {
            let waste_key = self.settings.effective_waste_key();
            if help.tab == HelpTab::Keys {
                let context =
                    overlay::rules_context(&self.screens.board, self.settings.game_options);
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
        self.sync_clock();
    }

    fn with_win_celebration(&mut self, modal: Modal) -> Modal {
        let Modal::Win(mut dialog) = modal else {
            return modal;
        };
        self.play_board_cues();
        let celebration = self.celebrations.pick(self.settings.celebrations);
        self.audio.play(SoundCue::Celebration(celebration));
        dialog.celebration = celebration;
        dialog.win = WinState::open(
            celebration::spec(celebration).frames,
            self.now,
            &self.settings,
            self.audio.status(),
        );
        Modal::Win(dialog)
    }

    pub(super) fn open_how_to_play(&mut self) {
        let context = overlay::rules_context(&self.screens.board, self.settings.game_options);
        let rules = HowToPlay::with_options(context.rules, context.options);
        self.open_modal(Modal::Help(HelpWindow::for_rules(rules)));
    }

    pub(in crate::app) fn close_modal(&mut self) {
        if matches!(self.modal, Some(Modal::Win(_))) {
            self.audio.stop(AudioChannel::Win);
        }
        self.modal = None;
        self.dock = DockState::default();
        self.screens.board.set_covered(false);
        if self.screen == Screen::Board {
            self.screens.board.resume_clock(self.now);
        }
    }
}
