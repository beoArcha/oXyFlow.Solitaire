use serde::{Deserialize, Serialize};

use super::AudioChannel;

/// The switch and level of one channel. Level is a percentage, clamped to 100 when applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelSettings {
    pub enabled: bool,
    pub level: u8,
}

impl ChannelSettings {
    pub fn clamped(mut self) -> Self {
        self.level = self.level.min(100);
        self
    }
}

impl Default for ChannelSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            level: 100,
        }
    }
}

/// A music genre in the shared music catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MusicGenre {
    Jazz,
    Pop,
    Electro,
    Calm,
    Retro,
}

impl MusicGenre {
    pub const ALL: [Self; 5] = [
        Self::Jazz,
        Self::Pop,
        Self::Electro,
        Self::Calm,
        Self::Retro,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Jazz => "jazz",
            Self::Pop => "pop",
            Self::Electro => "electro",
            Self::Calm => "calm",
            Self::Retro => "retro",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|genre| genre.id() == id)
    }

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Jazz => "audio.genre.jazz",
            Self::Pop => "audio.genre.pop",
            Self::Electro => "audio.genre.electro",
            Self::Calm => "audio.genre.calm",
            Self::Retro => "audio.genre.retro",
        }
    }
}

/// Which music genres may play. All genres are allowed by default; none allowed gives silence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MusicGenres {
    pub jazz: bool,
    pub pop: bool,
    pub electro: bool,
    pub calm: bool,
    pub retro: bool,
}

impl MusicGenres {
    pub const ALL: Self = Self {
        jazz: true,
        pop: true,
        electro: true,
        calm: true,
        retro: true,
    };
    pub const NONE: Self = Self {
        jazz: false,
        pop: false,
        electro: false,
        calm: false,
        retro: false,
    };

    pub const fn contains(self, genre: MusicGenre) -> bool {
        match genre {
            MusicGenre::Jazz => self.jazz,
            MusicGenre::Pop => self.pop,
            MusicGenre::Electro => self.electro,
            MusicGenre::Calm => self.calm,
            MusicGenre::Retro => self.retro,
        }
    }

    pub fn set(&mut self, genre: MusicGenre, enabled: bool) {
        match genre {
            MusicGenre::Jazz => self.jazz = enabled,
            MusicGenre::Pop => self.pop = enabled,
            MusicGenre::Electro => self.electro = enabled,
            MusicGenre::Calm => self.calm = enabled,
            MusicGenre::Retro => self.retro = enabled,
        }
    }

    pub const fn is_empty(self) -> bool {
        !(self.jazz || self.pop || self.electro || self.calm || self.retro)
    }
}

impl Default for MusicGenres {
    fn default() -> Self {
        Self::ALL
    }
}

/// Where background music plays when enabled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MusicPlace {
    #[default]
    InGameOnly,
    Everywhere,
}

/// The master level handed to the audio output while the sound is off.
pub const SILENT: u8 = 0;

/// The master level of a new player, and of an old save that kept only a level of 0.
const DEFAULT_MASTER: u8 = 70;

/// Master volume and the four content channels: music, game, win and menu effects, plus music
/// repertoire and placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "AudioOptionsFile")]
pub struct AudioOptions {
    /// Whether all sound is on. The master level keeps the player's value while this is off, so the
    /// level comes back when the sound does.
    pub enabled: bool,
    pub master: u8,
    pub music: ChannelSettings,
    pub game: ChannelSettings,
    pub win: ChannelSettings,
    pub menu: ChannelSettings,
    pub genres: MusicGenres,
    pub music_place: MusicPlace,
}

/// On-disk form: every field optional, so a save from before a field loads with the field's default.
/// A save without the switch takes it from the master level it has.
#[derive(Deserialize)]
#[serde(default)]
struct AudioOptionsFile {
    enabled: Option<bool>,
    master: Option<u8>,
    #[serde(
        default = "disabled_music_channel",
        deserialize_with = "deserialize_music_channel"
    )]
    music: ChannelSettings,
    game: ChannelSettings,
    win: ChannelSettings,
    menu: ChannelSettings,
    genres: MusicGenres,
    music_place: MusicPlace,
}

impl Default for AudioOptionsFile {
    fn default() -> Self {
        let defaults = AudioOptions::default();
        Self {
            enabled: None,
            master: None,
            music: disabled_music_channel(),
            game: defaults.game,
            win: defaults.win,
            menu: defaults.menu,
            genres: defaults.genres,
            music_place: defaults.music_place,
        }
    }
}

impl From<AudioOptionsFile> for AudioOptions {
    fn from(file: AudioOptionsFile) -> Self {
        let defaults = Self::default();
        let level = file.master.unwrap_or(defaults.master);
        let (enabled, master) = switch_of_old_save(level, file.enabled);
        Self {
            enabled,
            master,
            music: file.music,
            game: file.game,
            win: file.win,
            menu: file.menu,
            genres: file.genres,
            music_place: file.music_place,
        }
    }
}

/// The switch of a save without one: a level above 0 was sound on, and a level of 0 was sound off
/// with the default level kept for switching on again.
const fn switch_of_old_save(master: u8, enabled: Option<bool>) -> (bool, u8) {
    match enabled {
        Some(enabled) => (enabled, master),
        None if master > SILENT => (true, master),
        None => (false, DEFAULT_MASTER),
    }
}

const fn disabled_music_channel() -> ChannelSettings {
    ChannelSettings {
        enabled: false,
        level: 100,
    }
}

#[derive(Deserialize)]
#[serde(default = "disabled_music_fields")]
struct MusicChannelFields {
    enabled: bool,
    level: u8,
}

const fn disabled_music_fields() -> MusicChannelFields {
    MusicChannelFields {
        enabled: false,
        level: 100,
    }
}

fn deserialize_music_channel<'de, D>(deserializer: D) -> Result<ChannelSettings, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let fields = MusicChannelFields::deserialize(deserializer)?;
    Ok(ChannelSettings {
        enabled: fields.enabled,
        level: fields.level,
    })
}

impl Default for AudioOptions {
    fn default() -> Self {
        Self {
            enabled: true,
            master: DEFAULT_MASTER,
            music: ChannelSettings {
                enabled: false,
                ..ChannelSettings::default()
            },
            game: ChannelSettings::default(),
            win: ChannelSettings::default(),
            menu: ChannelSettings::default(),
            genres: MusicGenres::default(),
            music_place: MusicPlace::default(),
        }
    }
}

impl AudioOptions {
    /// Reconstructs the channel settings of a save made before P7-14.
    pub(crate) const fn from_legacy(volume: u8, cues: bool, music: bool) -> Self {
        let effects = ChannelSettings {
            enabled: cues,
            level: 100,
        };
        let (enabled, master) = switch_of_old_save(volume, None);
        Self {
            enabled,
            master,
            music: ChannelSettings {
                enabled: music,
                level: 100,
            },
            game: effects,
            win: effects,
            menu: effects,
            genres: MusicGenres::ALL,
            music_place: MusicPlace::InGameOnly,
        }
    }

    pub const fn channel(self, channel: AudioChannel) -> ChannelSettings {
        match channel {
            AudioChannel::Music => self.music,
            AudioChannel::Game => self.game,
            AudioChannel::Win => self.win,
            AudioChannel::Menu => self.menu,
        }
    }

    /// Clamps every percentage to 100 without changing the switches.
    pub fn clamped(mut self) -> Self {
        self.master = self.master.min(100);
        self.music = self.music.clamped();
        self.game = self.game.clamped();
        self.win = self.win.clamped();
        self.menu = self.menu.clamped();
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
