//! The seasons of the year. [`SEASONS`] is the one list of them: a new season is an entry here and
//! its texts. The switch ([`Settings::with_season`](super::Settings::with_season)) and the layer
//! over the settings of the player only carry out what an entry says.

use crate::audio::MusicGenre;
use crate::celebration::CelebrationFamily;
use crate::clock::Date;
use crate::i18n::Locale;
use crate::theme::ThemeId;

mod calendar;
mod choice;
mod layer;
mod look;
mod state;

pub(crate) use calendar::{SeasonDue, SeasonMoment};
pub use choice::{SeasonStart, SeasonsAsked};
pub(crate) use layer::{follow, holder, lay_over};
pub(crate) use look::{Look, Part};
pub(crate) use state::SeasonState;
pub use state::Seasons;

/// A day that comes every year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
    pub month: i64,
    pub day: i64,
}

/// Whose season it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SeasonScope {
    /// For players of every language.
    International,
    /// For players of one language of the game.
    Language(Locale),
}

/// One setting that a season changes, with the value it gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SeasonChange {
    /// The light theme for a player whose own theme is light, else the dark one.
    Theme { light: ThemeId, dark: ThemeId },
    /// The picture on the card backs, in the colours of the theme.
    CardBack(&'static str),
    /// The music genre that plays instead of the genres of the player.
    Music(MusicGenre),
    /// The win celebration that plays instead of the choice of the player.
    Win(CelebrationFamily),
}

impl SeasonChange {
    fn theme_pair(&self) -> Option<(ThemeId, ThemeId)> {
        if let Self::Theme { light, dark } = self {
            Some((*light, *dark))
        } else {
            None
        }
    }

    fn back(&self) -> Option<&'static str> {
        if let Self::CardBack(style) = self {
            Some(*style)
        } else {
            None
        }
    }

    fn genre(&self) -> Option<MusicGenre> {
        if let Self::Music(genre) = self {
            Some(*genre)
        } else {
            None
        }
    }

    fn family(&self) -> Option<CelebrationFamily> {
        if let Self::Win(family) = self {
            Some(*family)
        } else {
            None
        }
    }

    /// Whether this change gives `part` its value. The music of a season decides about every genre.
    fn sets(&self, part: Part) -> bool {
        match self {
            Self::Theme { .. } => part == Part::Theme,
            Self::CardBack(_) => matches!(part, Part::BackStyle | Part::BackColour),
            Self::Music(_) => matches!(part, Part::Genre(_)),
            Self::Win(_) => part == Part::Win,
        }
    }
}

/// A season as data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Season {
    /// The name in the saved settings; it never changes.
    pub id: &'static str,
    pub name_key: &'static str,
    pub first: Day,
    /// The last day belongs to the season. It may be earlier in the year than the first one: then
    /// the season goes over the new year.
    pub last: Day,
    pub scope: SeasonScope,
    /// Keys of the season's two-cell pictures in `assets/cards/seasons/plain.toml`; the first is
    /// the lead picture drawn beside the season name in Settings.
    pub pictures: &'static [&'static str],
    pub changes: &'static [SeasonChange],
}

/// The six pictures of Winter Holidays, lead picture first.
pub(crate) const WINTER_HOLIDAYS_PICTURES: &[&str] = &[
    "seasons/winter-holidays/snowman",
    "seasons/winter-holidays/christmas-tree",
    "seasons/winter-holidays/bauble",
    "seasons/winter-holidays/snowflake",
    "seasons/winter-holidays/fireworks",
    "seasons/winter-holidays/present",
];

/// The four pictures of Carnival, lead picture first.
pub(crate) const CARNIVAL_PICTURES: &[&str] = &[
    "seasons/carnival/mask",
    "seasons/carnival/feather",
    "seasons/carnival/drum",
    "seasons/carnival/confetti",
];

/// Every season of the game. The days of Carnival are the two weeks up to the day after Shrove Tuesday
/// of 2027, a feast that moves with Easter.
pub const SEASONS: &[Season] = &[
    Season {
        id: "winter_holidays",
        name_key: "settings.season.winter_holidays",
        first: Day { month: 12, day: 7 },
        last: Day { month: 1, day: 6 },
        scope: SeasonScope::International,
        pictures: WINTER_HOLIDAYS_PICTURES,
        changes: &[
            SeasonChange::Theme {
                light: ThemeId::SnowyHolidays,
                dark: ThemeId::FireworksEve,
            },
            SeasonChange::CardBack("snowman"),
            SeasonChange::Music(MusicGenre::Holiday),
            SeasonChange::Win(CelebrationFamily::WinterHolidays),
        ],
    },
    Season {
        id: "carnival",
        name_key: "settings.season.carnival",
        first: Day { month: 1, day: 28 },
        last: Day { month: 2, day: 10 },
        scope: SeasonScope::International,
        pictures: CARNIVAL_PICTURES,
        changes: &[
            SeasonChange::Theme {
                light: ThemeId::RioByDay,
                dark: ThemeId::VeniceByNight,
            },
            SeasonChange::CardBack("carnival"),
            SeasonChange::Music(MusicGenre::Carnival),
            SeasonChange::Win(CelebrationFamily::Carnival),
        ],
    },
];

impl Season {
    /// The first picture of this season, shown beside its name in Settings.
    pub const fn lead_picture(&self) -> Option<&'static str> {
        match self.pictures.first() {
            Some(picture) => Some(*picture),
            None => None,
        }
    }

    /// Whether `date` is one of the days of the season, the first and the last included.
    pub fn contains(&self, date: Date) -> bool {
        let day = Day {
            month: date.month,
            day: date.day,
        };
        if self.first <= self.last {
            self.first <= day && day <= self.last
        } else {
            self.first <= day || day <= self.last
        }
    }
}

#[cfg(test)]
mod calendar_tests;
#[cfg(test)]
mod choice_tests;
#[cfg(test)]
mod tests;
