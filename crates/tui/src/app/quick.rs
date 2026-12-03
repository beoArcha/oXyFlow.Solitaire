//! Syncing the open quick options dialog to the settings: every row changes the settings at once
//! and saves them for all games.

use super::{App, Modal};

impl App {
    /// Applies and saves changes from an open quick options dialog when any row changed.
    pub(super) fn sync_quick(&mut self) {
        let Some(Modal::Quick(state)) = &self.modal else {
            return;
        };
        let (aids, sound, music) = (state.aids, state.sound, state.music);
        let audio = &self.settings.audio;
        if aids == self.settings.aids() && sound == audio.sound() && music == audio.music.clamped()
        {
            return;
        }
        let mut settings = self.settings.with_aids(aids);
        settings.audio.set_sound(sound);
        settings.audio.music = music;
        self.apply_settings(settings);
    }
}
