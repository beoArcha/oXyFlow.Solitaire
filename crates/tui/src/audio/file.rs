//! The saved form of the audio options, and what a save from before a field means.

use serde::Deserialize;

use super::equalizer::EqualizerOptions;
use super::genres::MusicGenres;
use super::options::{AudioOptions, ChannelSettings, FULL_LEVEL, SILENT};

/// Former saved setting for whether music also played in the main menu. Kept only to read older
/// files; at runtime `menu_music.enabled` replaces it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum MusicPlace {
    InGameOnly,
    Everywhere,
}

/// What played before a save named it. These are not the defaults of a new player: a player who
/// upgrades keeps the sound they had.
mod before {
    use super::{ChannelSettings, EqualizerOptions, FULL_LEVEL, MusicPlace};

    pub(super) const MASTER: u8 = 70;
    pub(super) const MUSIC: ChannelSettings = ChannelSettings {
        enabled: false,
        level: FULL_LEVEL,
    };
    pub(super) const EFFECTS: ChannelSettings = ChannelSettings::FULL;
    pub(super) const MUSIC_PLACE: MusicPlace = MusicPlace::InGameOnly;
    pub(super) const FADES_ON_WIN: bool = true;
    pub(super) const EQUALIZER: EqualizerOptions = EqualizerOptions::FLAT;
}

/// Every field is optional, so a save from before a field still loads. Older channel names remain
/// here only to read saves written before the channels were reorganized.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct AudioOptionsFile {
    enabled: Option<bool>,
    master: Option<u8>,
    game_music: ChannelFile,
    menu_music: ChannelFile,
    win_music: ChannelFile,
    effects: ChannelFile,
    music: ChannelFile,
    game: ChannelFile,
    win: ChannelFile,
    menu: ChannelFile,
    genres: Option<MusicGenres>,
    music_place: Option<MusicPlace>,
    fades_on_win: Option<bool>,
    equalizer: Option<EqualizerOptions>,
}

/// Ratio by which menu cues are trimmed relative to board cues inside the shared effects channel,
/// matching the former menu-to-board default balance.
const MENU_EFFECT_RATIO: u8 = 2;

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

/// The highest effects level that makes neither board cues (1×) nor trimmed menu cues (0.5×) louder
/// than the older separate channels.
const fn merged_effects_level(game: u8, menu: u8) -> u8 {
    let game = if game > FULL_LEVEL { FULL_LEVEL } else { game };
    let menu = if menu > FULL_LEVEL { FULL_LEVEL } else { menu };
    let menu_cap = menu.saturating_mul(MENU_EFFECT_RATIO);
    if game < menu_cap { game } else { menu_cap }
}

impl From<AudioOptionsFile> for AudioOptions {
    fn from(file: AudioOptionsFile) -> Self {
        let (enabled, master) =
            switch_of_old_save(file.master.unwrap_or(before::MASTER), file.enabled);
        let old_music = file.music.or(before::MUSIC);
        let old_game = file.game.or(before::EFFECTS);
        let old_win = file.win.or(before::EFFECTS);
        let old_menu = file.menu.or(before::EFFECTS);
        let music_place = file.music_place.unwrap_or(before::MUSIC_PLACE);
        let menu_music_before = ChannelSettings {
            enabled: old_music.enabled && music_place == MusicPlace::Everywhere,
            level: old_music.level,
        };
        let mut menu_music = file.menu_music.or(menu_music_before);
        if file.music_place == Some(MusicPlace::InGameOnly) {
            menu_music.enabled = false;
        }
        let effects_before = ChannelSettings {
            enabled: old_game.enabled && old_menu.enabled,
            level: merged_effects_level(old_game.level, old_menu.level),
        };
        Self {
            enabled,
            master,
            game_music: file.game_music.or(old_music),
            menu_music,
            win_music: file.win_music.or(old_win),
            effects: file.effects.or(effects_before),
            genres: file.genres.unwrap_or(MusicGenres::CLASSIC),
            fades_on_win: file.fades_on_win.unwrap_or(before::FADES_ON_WIN),
            equalizer: file
                .equalizer
                .map_or(before::EQUALIZER, EqualizerOptions::clamped),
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
