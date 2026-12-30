//! Syncing the open quick options or win dialog to settings and audio: every change applies
//! and saves at once.

use super::{App, Modal};
use crate::audio::AudioChannel;

impl App {
    /// Applies and saves changes from an open quick options or win dialog when any setting changed.
    pub(super) fn sync_quick(&mut self) {
        if let Some(Modal::Win(dialog)) = &mut self.overlays.modal {
            let win = &mut dialog.win;
            if win.stop_sound {
                win.stop_sound = false;
                self.services.audio.stop(AudioChannel::WinMusic);
            }
            let next_win = win.win_channel.clamped();
            if next_win != self.settings.audio.win_music.clamped() {
                let mut settings = self.settings.clone();
                settings.audio.win_music = next_win;
                self.apply_settings(settings);
            }
            return;
        }
        let Some(Modal::Quick(state)) = &self.overlays.modal else {
            return;
        };
        let (aids, sound, game_music, effects) =
            (state.aids, state.sound, state.game_music, state.effects);
        let audio = &self.settings.audio;
        if aids == self.settings.aids()
            && sound == audio.sound()
            && game_music == audio.game_music.clamped()
            && effects == audio.effects.clamped()
        {
            return;
        }
        let mut settings = self.settings.with_aids(aids);
        settings.audio.set_sound(sound);
        settings.audio.game_music = game_music;
        settings.audio.effects = effects;
        self.apply_settings(settings);
    }
}
