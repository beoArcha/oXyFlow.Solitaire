use super::{AudioChannel, MusicGenres};
use crate::settings::{CelebrationFamilies, Settings};

/// A short sound the player asks for in order to judge the settings, whatever the switches say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundSample {
    /// A card placed, then a short win phrase: the sound as a whole and its timbre.
    Overall,
    /// A typical game effect.
    Game,
    /// A typical menu effect.
    Menu,
    /// The start of a win piece of one of these families.
    Win(CelebrationFamilies),
    /// The start of a music piece of one of these genres.
    Music(MusicGenres),
    /// A win over music: a music piece of these genres, then a win piece of these families over it.
    /// The fade is the setting "Fades on a win", as in a real win.
    FadeOnWin {
        genres: MusicGenres,
        families: CelebrationFamilies,
    },
}

impl SoundSample {
    /// The sample of a channel under `settings`.
    pub const fn of_channel(channel: AudioChannel, settings: &Settings) -> Self {
        match channel {
            AudioChannel::Music => Self::Music(settings.audio.genres),
            AudioChannel::Game => Self::Game,
            AudioChannel::Win => Self::Win(settings.celebrations),
            AudioChannel::Menu => Self::Menu,
        }
    }
}
