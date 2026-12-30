use serde::{Deserialize, Serialize};

use super::AudioChannel;
use super::equalizer::EqualizerOptions;
use super::file::AudioOptionsFile;
use super::genres::MusicGenres;

/// The switch and level of one channel. Level is a percentage, clamped to 100 when applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ChannelSettings {
    pub enabled: bool,
    pub level: u8,
}

impl ChannelSettings {
    /// Switched on at the top of the scale.
    pub const FULL: Self = Self {
        enabled: true,
        level: FULL_LEVEL,
    };

    pub fn clamped(mut self) -> Self {
        self.level = self.level.min(FULL_LEVEL);
        self
    }
}

/// The state of a sound row before the settings reach it, not the default of any channel.
impl Default for ChannelSettings {
    fn default() -> Self {
        Self::FULL
    }
}

/// The master level handed to the audio output while the sound is off.
pub const SILENT: u8 = 0;

/// The top of a master or channel level, in percent.
pub(super) const FULL_LEVEL: u8 = 100;

/// Maximum volume and the four content channels: game music, menu music, win music and effects,
/// plus music repertoire and win fade behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "AudioOptionsFile")]
pub struct AudioOptions {
    /// Whether all sound is on. The master level keeps the player's value while this is off, so the
    /// level comes back when the sound does.
    pub enabled: bool,
    pub master: u8,
    pub game_music: ChannelSettings,
    pub menu_music: ChannelSettings,
    pub win_music: ChannelSettings,
    pub effects: ChannelSettings,
    pub genres: MusicGenres,
    pub fades_on_win: bool,
    pub equalizer: EqualizerOptions,
}

impl AudioOptions {
    pub const fn channel(self, channel: AudioChannel) -> ChannelSettings {
        match channel {
            AudioChannel::GameMusic => self.game_music,
            AudioChannel::MenuMusic => self.menu_music,
            AudioChannel::WinMusic => self.win_music,
            AudioChannel::Effects => self.effects,
        }
    }

    /// Clamps every percentage to 100 without changing the switches.
    pub fn clamped(mut self) -> Self {
        self.master = self.master.min(FULL_LEVEL);
        self.game_music = self.game_music.clamped();
        self.menu_music = self.menu_music.clamped();
        self.win_music = self.win_music.clamped();
        self.effects = self.effects.clamped();
        self.equalizer = self.equalizer.clamped();
        self
    }

    /// The switch and the master level of all sound, in the form one sound row uses.
    pub fn sound(&self) -> ChannelSettings {
        ChannelSettings {
            enabled: self.enabled,
            level: self.master,
        }
        .clamped()
    }

    pub fn set_sound(&mut self, sound: ChannelSettings) {
        let sound = sound.clamped();
        self.enabled = sound.enabled;
        self.master = sound.level;
    }
}

/// The slice of the settings that audio output depends on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioSettings {
    pub style: String,
    pub audio: AudioOptions,
}
