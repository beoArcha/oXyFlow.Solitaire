//! The quick choices of the running game. The settings hold the defaults of the board aids; a new
//! game copies them into `quick`, and the board toggles and the quick options dialog change only
//! that copy. The board draws with `running`, the settings with the quick choices laid over them,
//! so a default changed in Settings never reaches a game in progress. "Save as default" is the one
//! way back from the game to the settings. The sound rows are the exception: they change the
//! settings at once and are saved for every game, while the aids stay choices of the running game.

use super::{App, Modal};
use crate::settings::{Aids, Settings};

impl App {
    /// The aids of the running game: the defaults of the settings until a quick choice changes one.
    pub fn aids(&self) -> Aids {
        self.quick
    }

    /// A new game starts from the defaults of the settings.
    pub(super) fn reset_quick(&mut self) {
        self.set_quick(self.settings.aids());
    }

    pub(super) fn set_quick(&mut self, aids: Aids) {
        self.quick = aids;
        self.refresh_running();
    }

    pub(super) fn refresh_running(&mut self) {
        self.running = self.settings.with_aids(self.quick);
    }

    /// The remembered level starts as the volume of the program start, or as the default volume
    /// when that one is 0, so switching the sound on always gives a level above 0.
    pub(super) fn reset_sound_restore(&mut self) {
        let volume = self.settings.audio.master.min(100);
        self.sound_restore = if volume == 0 {
            Settings::default().audio.master
        } else {
            volume
        };
    }

    /// Hands an open quick options dialog the volume in effect and the remembered level. A volume
    /// above 0 at opening becomes the remembered level.
    pub(super) fn prepare_quick(&mut self, modal: &mut Modal) {
        let Modal::Quick(state) = modal else {
            return;
        };
        let volume = self.settings.audio.master.min(100);
        if volume > 0 {
            self.sound_restore = volume;
        }
        state.volume = volume;
        state.restore = self.sound_restore;
    }

    /// Copies the choices of an open quick options dialog to the game. The sound rows save at once
    /// for every game; a sound change never carries the aids of the running game into the settings.
    pub(super) fn sync_quick(&mut self) {
        let Some(Modal::Quick(state)) = &self.modal else {
            return;
        };
        let (aids, volume, restore) = (state.aids, state.volume.min(100), state.restore);
        self.sound_restore = restore;
        if aids != self.quick {
            self.set_quick(aids);
        }
        if volume != self.settings.audio.master {
            let mut settings = self.settings.clone();
            settings.audio.master = volume;
            self.apply_settings(settings);
        }
    }

    /// The quick choices become the defaults for new games and are saved with the settings.
    pub(super) fn save_quick(&mut self) {
        let settings = self.settings.with_aids(self.quick);
        self.apply_settings(settings);
        self.board.announce_defaults_saved();
    }
}
