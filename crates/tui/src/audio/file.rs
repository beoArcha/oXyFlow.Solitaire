//! The saved form of the audio options, and what a save from before a field means.

use serde::Deserialize;

use super::genres::{MusicGenres, MusicPlace};
use super::options::{AudioOptions, ChannelSettings, FULL_LEVEL, SILENT};

/// What played before a save named it. These are not the defaults of a new player: a player who
/// upgrades keeps the sound they had.
mod before {
    use super::{ChannelSettings, FULL_LEVEL, MusicPlace};

    pub(super) const MASTER: u8 = 70;
    pub(super) const MUSIC: ChannelSettings = ChannelSettings {
        enabled: false,
        level: FULL_LEVEL,
    };
    pub(super) const EFFECTS: ChannelSettings = ChannelSettings::FULL;
    pub(super) const MUSIC_PLACE: MusicPlace = MusicPlace::InGameOnly;
    pub(super) const FADES_ON_WIN: bool = true;
}

/// Every field is optional, so a save from before a field still loads.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct AudioOptionsFile {
    enabled: Option<bool>,
    master: Option<u8>,
    music: ChannelFile,
    game: ChannelFile,
    win: ChannelFile,
    menu: ChannelFile,
    genres: Option<MusicGenres>,
    music_place: Option<MusicPlace>,
    fades_on_win: Option<bool>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct ChannelFile {
    enabled: Option<bool>,
    level: Option<u8>,
}

impl ChannelFile {
    fn or(self, before: ChannelSettings) -> ChannelSettings {
        ChannelSettings {
            enabled: self.enabled.unwrap_or(before.enabled),
            level: self.level.unwrap_or(before.level),
        }
    }
}

impl From<AudioOptionsFile> for AudioOptions {
    fn from(file: AudioOptionsFile) -> Self {
        let (enabled, master) =
            switch_of_old_save(file.master.unwrap_or(before::MASTER), file.enabled);
        Self {
            enabled,
            master,
            music: file.music.or(before::MUSIC),
            game: file.game.or(before::EFFECTS),
            win: file.win.or(before::EFFECTS),
            menu: file.menu.or(before::EFFECTS),
            genres: file.genres.unwrap_or(MusicGenres::CLASSIC),
            music_place: file.music_place.unwrap_or(before::MUSIC_PLACE),
            fades_on_win: file.fades_on_win.unwrap_or(before::FADES_ON_WIN),
        }
    }
}

/// The switch of a save without one: a level above 0 was sound on, and a level of 0 was sound off
/// with the level of that time kept for switching on again.
const fn switch_of_old_save(master: u8, enabled: Option<bool>) -> (bool, u8) {
    match enabled {
        Some(enabled) => (enabled, master),
        None if master > SILENT => (true, master),
        None => (false, before::MASTER),
    }
}

impl AudioOptions {
    /// The options of a save made before the audio options existed, from its three fields.
    pub(crate) fn from_legacy(volume: Option<u8>, cues: Option<bool>, music: Option<bool>) -> Self {
        let effects = || ChannelFile {
            enabled: cues,
            level: None,
        };
        AudioOptionsFile {
            master: volume,
            music: ChannelFile {
                enabled: music,
                level: None,
            },
            game: effects(),
            win: effects(),
            menu: effects(),
            ..AudioOptionsFile::default()
        }
        .into()
    }
}
