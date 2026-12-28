//! The rows of the Sound tab and the switch each of them depends on.

use crate::audio::{AudioChannel, MusicGenre};

/// A combined sound row (switch, track and typed percentage). `MenuEffects` keeps the present row
/// working as an alias to the single effects channel until the interface replaces the row list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundSlider {
    Master,
    Channel(AudioChannel),
    MenuEffects,
}

/// Any row of the Sound tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundField {
    Style,
    Slider(SoundSlider),
    Genre(MusicGenre),
    MusicPlace,
    FadesOnWin,
    Celebration,
    /// Opens the player window.
    Player,
}

impl SoundField {
    pub const MASTER: Self = Self::Slider(SoundSlider::Master);
    pub const MUSIC: Self = Self::Slider(SoundSlider::Channel(AudioChannel::GameMusic));

    /// Every Sound tab row, in canonical order.
    #[cfg(test)]
    pub const ALL: [Self; 15] = [
        Self::MASTER,
        Self::Style,
        Self::MUSIC,
        Self::MusicPlace,
        Self::Genre(MusicGenre::Jazz),
        Self::Genre(MusicGenre::Pop),
        Self::Genre(MusicGenre::Electro),
        Self::Genre(MusicGenre::Calm),
        Self::Genre(MusicGenre::Holiday),
        Self::FadesOnWin,
        Self::Slider(SoundSlider::Channel(AudioChannel::Effects)),
        Self::Slider(SoundSlider::Channel(AudioChannel::WinMusic)),
        Self::Slider(SoundSlider::MenuEffects),
        Self::Celebration,
        Self::Player,
    ];

    /// The switch that blocks this row while the output works, if any.
    pub(crate) const fn blocker(self, sound_enabled: bool, music_enabled: bool) -> Option<Self> {
        match self {
            Self::Slider(SoundSlider::Master) | Self::Celebration | Self::Player => None,
            Self::Style | Self::Slider(SoundSlider::Channel(_) | SoundSlider::MenuEffects) => {
                if sound_enabled {
                    None
                } else {
                    Some(Self::MASTER)
                }
            }
            Self::MusicPlace | Self::Genre(_) | Self::FadesOnWin => {
                if !sound_enabled {
                    Some(Self::MASTER)
                } else if !music_enabled {
                    Some(Self::MUSIC)
                } else {
                    None
                }
            }
        }
    }
}
