//! The audio contract. The application (`oxysol`) implements it; the TUI only emits cues.

use serde::{Deserialize, Deserializer, Serialize};

/// A semantic sound event. Cues duplicate visible feedback and never replace it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundCue {
    CardPick,
    CardPlace,
    CardFlip,
    StockDeal,
    Illegal,
    Undo,
    Hint,
    Win,
    MenuMove,
    MenuSelect,
}

/// One independently controlled audio channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioChannel {
    Music,
    Game,
    Win,
    Menu,
}

impl AudioChannel {
    pub const ALL: [Self; 4] = [Self::Music, Self::Game, Self::Win, Self::Menu];
}

impl SoundCue {
    /// The effects channel that owns this cue.
    pub const fn channel(self) -> AudioChannel {
        match self {
            Self::Win => AudioChannel::Win,
            Self::MenuMove | Self::MenuSelect => AudioChannel::Menu,
            Self::CardPick
            | Self::CardPlace
            | Self::CardFlip
            | Self::StockDeal
            | Self::Illegal
            | Self::Undo
            | Self::Hint => AudioChannel::Game,
        }
    }
}

/// The switch and level of one channel. Level is a percentage, clamped to 100 when applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelSettings {
    pub enabled: bool,
    pub level: u8,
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

/// Master volume and the four content channels: music, game, win and menu effects, plus music
/// repertoire and placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioOptions {
    pub master: u8,
    pub music: ChannelSettings,
    pub game: ChannelSettings,
    pub win: ChannelSettings,
    pub menu: ChannelSettings,
    pub genres: MusicGenres,
    pub music_place: MusicPlace,
    #[serde(skip)]
    present: bool,
}

impl Default for AudioOptions {
    fn default() -> Self {
        Self {
            master: 70,
            music: ChannelSettings {
                enabled: false,
                ..ChannelSettings::default()
            },
            game: ChannelSettings::default(),
            win: ChannelSettings::default(),
            menu: ChannelSettings::default(),
            genres: MusicGenres::default(),
            music_place: MusicPlace::default(),
            present: true,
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
        Self {
            master: volume,
            music: ChannelSettings {
                enabled: music,
                level: 100,
            },
            game: effects,
            win: effects,
            menu: effects,
            genres: MusicGenres::ALL,
            music_place: MusicPlace::InGameOnly,
            present: true,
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

    /// Whether the legacy Sound cues row reads as on.
    pub const fn effects_enabled(self) -> bool {
        self.game.enabled && self.win.enabled && self.menu.enabled
    }

    /// Switches all three effects channels together for the legacy Sound cues row.
    pub fn set_effects_enabled(&mut self, enabled: bool) {
        self.game.enabled = enabled;
        self.win.enabled = enabled;
        self.menu.enabled = enabled;
    }

    /// Clamps every percentage to 100 without changing the switches.
    pub fn clamped(mut self) -> Self {
        self.master = self.master.min(100);
        self.music.level = self.music.level.min(100);
        self.game.level = self.game.level.min(100);
        self.win.level = self.win.level.min(100);
        self.menu.level = self.menu.level.min(100);
        self
    }

    pub(crate) fn missing() -> Self {
        Self {
            present: false,
            ..Self::default()
        }
    }

    pub(crate) const fn is_missing(&self) -> bool {
        !self.present
    }

    pub(crate) fn deserialize_present<'de, D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let mut options = Self::deserialize(deserializer)?;
        options.present = true;
        Ok(options)
    }
}

/// The slice of the settings that audio output depends on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioSettings {
    pub style: String,
    pub audio: AudioOptions,
}

/// Why sound is or is not available. `Ready` is the only status in which sound can be produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioStatus {
    Ready,
    /// The session is remote (an SSH session), where no device is opened.
    RemoteSession,
    /// The build has no sound output: the `audio` feature is off, as in the Linux release builds.
    NotBuilt,
    /// No sound output device exists or the device stopped working.
    NoDevice,
    /// The device works, but the selected sound style cannot be loaded.
    StyleFailed,
}

impl AudioStatus {
    pub const fn is_ready(self) -> bool {
        matches!(self, Self::Ready)
    }
}

/// A sound style the settings offer: its folder id and the name its `style.toml` gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleInfo {
    pub id: String,
    pub name: String,
}

/// Sound output. Implementations must never block and never fail the game.
pub trait Audio {
    /// Why sound is or is not available right now.
    fn status(&self) -> AudioStatus;
    /// Whether sound can be produced now: the status is [`AudioStatus::Ready`].
    fn available(&self) -> bool {
        self.status().is_ready()
    }
    /// Applies new settings; called at start-up and after every change.
    fn configure(&mut self, settings: &AudioSettings);
    /// Plays one cue.
    fn play(&mut self, cue: SoundCue);
    /// Stops the sound of one channel immediately without changing its settings.
    fn stop(&mut self, channel: AudioChannel);
    /// Updates whether the player is currently in a game.
    fn set_in_game(&mut self, _in_game: bool) {}
}

/// Silent audio that reports the reason it is silent. Used when sound is unavailable or disabled at
/// build time; it never reports `Ready`.
#[derive(Debug, Clone, Copy)]
pub struct NullAudio {
    status: AudioStatus,
}

impl NullAudio {
    pub const fn new(status: AudioStatus) -> Self {
        Self { status }
    }
}

impl Audio for NullAudio {
    fn status(&self) -> AudioStatus {
        self.status
    }

    fn configure(&mut self, _settings: &AudioSettings) {}

    fn play(&mut self, _cue: SoundCue) {}

    fn stop(&mut self, _channel: AudioChannel) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> AudioSettings {
        AudioSettings {
            style: "default".to_owned(),
            audio: AudioOptions::default(),
        }
    }

    #[test]
    fn null_audio_is_unavailable_with_the_status_it_was_given_and_accepts_everything() {
        let mut audio = NullAudio::new(AudioStatus::NotBuilt);
        audio.configure(&settings());
        audio.play(SoundCue::Win);
        audio.stop(AudioChannel::Win);
        audio.stop(AudioChannel::Music);
        audio.set_in_game(true);
        audio.set_in_game(false);
        assert_eq!(audio.status(), AudioStatus::NotBuilt);
        assert!(!audio.available());
    }

    #[test]
    fn music_genres_round_trip_and_toggle() {
        for genre in MusicGenre::ALL {
            assert_eq!(MusicGenre::from_id(genre.id()), Some(genre));
            assert!(genre.label_key().starts_with("audio.genre."));
        }
        assert_eq!(MusicGenre::from_id("unknown"), None);
        let mut genres = MusicGenres::default();
        assert!(!genres.is_empty());
        for genre in MusicGenre::ALL {
            assert!(genres.contains(genre));
            genres.set(genre, false);
            assert!(!genres.contains(genre));
        }
        assert!(genres.is_empty());
        assert_eq!(genres, MusicGenres::NONE);
        assert_eq!(MusicPlace::default(), MusicPlace::InGameOnly);
    }

    #[test]
    fn every_cue_belongs_to_its_effects_channel() {
        let cues = [
            (SoundCue::CardPick, AudioChannel::Game),
            (SoundCue::CardPlace, AudioChannel::Game),
            (SoundCue::CardFlip, AudioChannel::Game),
            (SoundCue::StockDeal, AudioChannel::Game),
            (SoundCue::Illegal, AudioChannel::Game),
            (SoundCue::Undo, AudioChannel::Game),
            (SoundCue::Hint, AudioChannel::Game),
            (SoundCue::Win, AudioChannel::Win),
            (SoundCue::MenuMove, AudioChannel::Menu),
            (SoundCue::MenuSelect, AudioChannel::Menu),
        ];
        for (cue, channel) in cues {
            assert_eq!(cue.channel(), channel);
        }
    }

    #[test]
    fn only_the_ready_status_is_available() {
        assert!(AudioStatus::Ready.is_ready());
        assert!(!AudioStatus::RemoteSession.is_ready());
        assert!(!AudioStatus::NotBuilt.is_ready());
        assert!(!AudioStatus::NoDevice.is_ready());
        assert!(!AudioStatus::StyleFailed.is_ready());
    }
}
