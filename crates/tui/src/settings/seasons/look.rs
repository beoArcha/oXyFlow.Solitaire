//! The settings that a season can change, as one value.

use crate::audio::{MusicGenre, MusicGenres};
use crate::celebration::CelebrationFamilies;
use crate::settings::Settings;
use crate::theme::{CardBack, ThemeId};

/// The values of all settings that a season can change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Look {
    pub(super) theme: ThemeId,
    pub(super) back_style: String,
    pub(super) card_back: CardBack,
    pub(super) genres: MusicGenres,
    pub(super) celebrations: CelebrationFamilies,
}

/// One setting of a [`Look`]. Each music genre is a switch of its own, as in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Theme,
    BackStyle,
    BackColour,
    Genre(MusicGenre),
    Win,
}

impl Part {
    pub(super) fn all() -> impl Iterator<Item = Self> {
        [Self::Theme, Self::BackStyle, Self::BackColour, Self::Win]
            .into_iter()
            .chain(MusicGenre::ALL.map(Self::Genre))
    }

    /// The name in the saved settings.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::BackStyle => "back_style",
            Self::BackColour => "card_back",
            Self::Genre(genre) => genre.id(),
            Self::Win => "celebrations",
        }
    }
}

impl Look {
    pub(super) fn of(settings: &Settings) -> Self {
        Self {
            theme: settings.theme,
            back_style: settings.back_style.clone(),
            card_back: settings.card_back,
            genres: settings.audio.genres,
            celebrations: settings.celebrations,
        }
    }

    /// Writes this look into `settings`.
    pub(crate) fn put_into(&self, settings: &mut Settings) {
        settings.theme = self.theme;
        settings.back_style.clone_from(&self.back_style);
        settings.card_back = self.card_back;
        settings.audio.genres = self.genres;
        settings.celebrations = self.celebrations;
    }

    pub(super) fn differs(&self, other: &Self, part: Part) -> bool {
        match part {
            Part::Theme => self.theme != other.theme,
            Part::BackStyle => self.back_style != other.back_style,
            Part::BackColour => self.card_back != other.card_back,
            Part::Genre(genre) => self.genres.contains(genre) != other.genres.contains(genre),
            Part::Win => self.celebrations != other.celebrations,
        }
    }

    pub(super) fn take(&mut self, other: &Self, part: Part) {
        match part {
            Part::Theme => self.theme = other.theme,
            Part::BackStyle => self.back_style.clone_from(&other.back_style),
            Part::BackColour => self.card_back = other.card_back,
            Part::Genre(genre) => self.genres.set(genre, other.genres.contains(genre)),
            Part::Win => self.celebrations = other.celebrations,
        }
    }
}
