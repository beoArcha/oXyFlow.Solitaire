use super::MusicGenre;
use super::MusicGenres;
use crate::celebration::CelebrationFamilies;

/// A short sound the player asks for in order to judge the settings, whatever the switches say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundSample {
    /// A card placed, then a short win phrase: the sound as a whole and its timbre.
    Overall,
    /// The start of a win piece of one of these families.
    Win(CelebrationFamilies),
    /// The start of a music piece of one of these genres.
    Music(MusicGenres),
    /// The start of a music piece of one genre row.
    Genre(MusicGenre),
    /// A win over music: a music piece of these genres, then a win piece of these families over it.
    /// The fade is the setting "Fades on a win", as in a real win.
    FadeOnWin {
        genres: MusicGenres,
        families: CelebrationFamilies,
    },
}
