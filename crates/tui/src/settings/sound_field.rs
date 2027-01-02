//! The rows of the Sound tab and the switch each of them depends on.

use crate::audio::{AudioChannel, MusicGenre};

/// A combined sound row (switch, track and typed percentage): maximum volume or one of the four
/// content channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundSlider {
    Master,
    Channel(AudioChannel),
}

/// Any row of the Sound tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundField {
    Style,
    Slider(SoundSlider),
    Genre(MusicGenre),
    FadesOnWin,
    Celebration,
    /// Opens the player window.
    Player,
}

impl SoundField {
    pub const MASTER: Self = Self::Slider(SoundSlider::Master);
    pub const GAME_MUSIC: Self = Self::Slider(SoundSlider::Channel(AudioChannel::GameMusic));
    pub const MENU_MUSIC: Self = Self::Slider(SoundSlider::Channel(AudioChannel::MenuMusic));
    pub const WIN_MUSIC: Self = Self::Slider(SoundSlider::Channel(AudioChannel::WinMusic));
    pub const EFFECTS: Self = Self::Slider(SoundSlider::Channel(AudioChannel::Effects));

    /// Every Sound tab row, in canonical order.
    #[cfg(test)]
    pub const ALL: [Self; 16] = [
        Self::MASTER,
        Self::Style,
        Self::GAME_MUSIC,
        Self::MENU_MUSIC,
        Self::Genre(MusicGenre::Jazz),
        Self::Genre(MusicGenre::Pop),
        Self::Genre(MusicGenre::Electro),
        Self::Genre(MusicGenre::Calm),
        Self::Genre(MusicGenre::Holiday),
        Self::Genre(MusicGenre::Carnival),
        Self::Genre(MusicGenre::Valentine),
        Self::FadesOnWin,
        Self::WIN_MUSIC,
        Self::EFFECTS,
        Self::Celebration,
        Self::Player,
    ];

    /// The switch that blocks this row while the output works, if any.
    pub(crate) const fn blocker(
        self,
        sound_enabled: bool,
        game_music_enabled: bool,
        menu_music_enabled: bool,
    ) -> Option<Self> {
        match self {
            Self::Slider(SoundSlider::Master) | Self::Celebration | Self::Player => None,
            Self::Style | Self::Slider(SoundSlider::Channel(_)) => {
                if sound_enabled {
                    None
                } else {
                    Some(Self::MASTER)
                }
            }
            Self::Genre(_) => {
                if !sound_enabled {
                    Some(Self::MASTER)
                } else if !game_music_enabled && !menu_music_enabled {
                    Some(Self::GAME_MUSIC)
                } else {
                    None
                }
            }
            Self::FadesOnWin => {
                if !sound_enabled {
                    Some(Self::MASTER)
                } else if !game_music_enabled {
                    Some(Self::GAME_MUSIC)
                } else {
                    None
                }
            }
        }
    }
}
