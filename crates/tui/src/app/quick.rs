//! Syncing the open quick options or win dialog to settings and audio: every change applies
//! and saves at once.

use super::{App, Modal};
use crate::audio::{AudioChannel, ChannelSettings, MusicPlace};

impl App {
    /// Applies and saves changes from an open quick options or win dialog when any setting changed.
    pub(super) fn sync_quick(&mut self) {
        if let Some(Modal::Win(dialog)) = &mut self.modal {
            let win = &mut dialog.win;
            if win.stop_sound {
                win.stop_sound = false;
                self.audio.stop(AudioChannel::WinMusic);
            }
            let next_win = win.win_channel.clamped();
            if next_win != self.settings.audio.win_music.clamped() {
                let mut settings = self.settings.clone();
                settings.audio.win_music = next_win;
                self.apply_settings(settings);
            }
            return;
        }
        let Some(Modal::Quick(state)) = &self.modal else {
            return;
        };
        let (aids, sound, music) = (state.aids, state.sound, state.music);
        let audio = &self.settings.audio;
        if aids == self.settings.aids()
            && sound == audio.sound()
            && music == audio.game_music.clamped()
        {
            return;
        }
        let mut settings = self.settings.with_aids(aids);
        settings.audio.set_sound(sound);
        settings.audio.game_music = music;
        settings.audio.menu_music = ChannelSettings {
            enabled: music.enabled && settings.audio.music_place == MusicPlace::Everywhere,
            level: music.level,
        };
        self.apply_settings(settings);
    }
}
