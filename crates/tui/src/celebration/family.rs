//! The families of win celebrations and which of them the player allows.

use serde::{Deserialize, Serialize};

/// A family of win celebrations that may be chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CelebrationFamily {
    DrumRoll,
    Trumpets,
    WinterHolidays,
    Carnival,
    ValentinesDay,
}

impl CelebrationFamily {
    pub const ALL: [Self; 5] = [
        Self::DrumRoll,
        Self::Trumpets,
        Self::WinterHolidays,
        Self::Carnival,
        Self::ValentinesDay,
    ];

    /// The manifest tag of the pieces of this family. A season tag stands next to the solo tag of
    /// a win piece, so season families come after the classic families in [`Self::ALL`]. It is never
    /// the id of a music genre, because a piece with such a tag counts as music of that genre.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::DrumRoll => "drums",
            Self::Trumpets => "trumpets",
            Self::WinterHolidays => "winter",
            Self::Carnival => "confetti",
            Self::ValentinesDay => "sweetheart",
        }
    }
}

/// The celebration families allowed for the win screen. The player chooses one classic family or
/// General, which is saved as [`Self::CLASSIC`]; any other saved set (including an old save naming
/// a season family) loads as General.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "CelebrationFamiliesFile")]
pub struct CelebrationFamilies {
    pub drum_roll: bool,
    pub trumpets: bool,
    pub winter_holidays: bool,
    pub carnival: bool,
    pub valentines_day: bool,
}

#[derive(Deserialize)]
#[serde(default)]
struct CelebrationFamiliesFile {
    drum_roll: bool,
    trumpets: bool,
    winter_holidays: bool,
    carnival: bool,
}

impl Default for CelebrationFamiliesFile {
    fn default() -> Self {
        let CelebrationFamilies {
            drum_roll,
            trumpets,
            winter_holidays,
            carnival,
            ..
        } = CelebrationFamilies::CLASSIC;
        Self {
            drum_roll,
            trumpets,
            winter_holidays,
            carnival,
        }
    }
}

impl From<CelebrationFamiliesFile> for CelebrationFamilies {
    fn from(file: CelebrationFamiliesFile) -> Self {
        let saved = Self {
            drum_roll: file.drum_roll,
            trumpets: file.trumpets,
            winter_holidays: file.winter_holidays,
            carnival: file.carnival,
            ..Self::NONE
        };
        match saved.single() {
            Some(CelebrationFamily::DrumRoll) => Self::only(CelebrationFamily::DrumRoll),
            Some(CelebrationFamily::Trumpets) => Self::only(CelebrationFamily::Trumpets),
            Some(
                CelebrationFamily::WinterHolidays
                | CelebrationFamily::Carnival
                | CelebrationFamily::ValentinesDay,
            )
            | None => Self::CLASSIC,
        }
    }
}

impl CelebrationFamilies {
    pub const NONE: Self = Self {
        drum_roll: false,
        trumpets: false,
        winter_holidays: false,
        carnival: false,
        valentines_day: false,
    };
    /// The families of every season.
    pub const CLASSIC: Self = Self {
        drum_roll: true,
        trumpets: true,
        winter_holidays: false,
        carnival: false,
        valentines_day: false,
    };

    pub const fn only(family: CelebrationFamily) -> Self {
        Self {
            drum_roll: matches!(family, CelebrationFamily::DrumRoll),
            trumpets: matches!(family, CelebrationFamily::Trumpets),
            winter_holidays: matches!(family, CelebrationFamily::WinterHolidays),
            carnival: matches!(family, CelebrationFamily::Carnival),
            valentines_day: matches!(family, CelebrationFamily::ValentinesDay),
        }
    }

    /// The family of a set of one.
    pub const fn single(self) -> Option<CelebrationFamily> {
        let Self {
            drum_roll,
            trumpets,
            winter_holidays,
            carnival,
            valentines_day,
        } = self;
        match (
            drum_roll,
            trumpets,
            winter_holidays,
            carnival,
            valentines_day,
        ) {
            (true, false, false, false, false) => Some(CelebrationFamily::DrumRoll),
            (false, true, false, false, false) => Some(CelebrationFamily::Trumpets),
            (false, false, true, false, false) => Some(CelebrationFamily::WinterHolidays),
            (false, false, false, true, false) => Some(CelebrationFamily::Carnival),
            (false, false, false, false, true) => Some(CelebrationFamily::ValentinesDay),
            _ => None,
        }
    }

    pub const fn contains(self, family: CelebrationFamily) -> bool {
        match family {
            CelebrationFamily::DrumRoll => self.drum_roll,
            CelebrationFamily::Trumpets => self.trumpets,
            CelebrationFamily::WinterHolidays => self.winter_holidays,
            CelebrationFamily::Carnival => self.carnival,
            CelebrationFamily::ValentinesDay => self.valentines_day,
        }
    }

    pub fn set(&mut self, family: CelebrationFamily, enabled: bool) {
        match family {
            CelebrationFamily::DrumRoll => self.drum_roll = enabled,
            CelebrationFamily::Trumpets => self.trumpets = enabled,
            CelebrationFamily::WinterHolidays => self.winter_holidays = enabled,
            CelebrationFamily::Carnival => self.carnival = enabled,
            CelebrationFamily::ValentinesDay => self.valentines_day = enabled,
        }
    }

    pub const fn is_empty(self) -> bool {
        !(self.drum_roll
            || self.trumpets
            || self.winter_holidays
            || self.carnival
            || self.valentines_day)
    }

    /// All families present in either `self` or `other`.
    pub const fn union(self, other: Self) -> Self {
        Self {
            drum_roll: self.drum_roll || other.drum_roll,
            trumpets: self.trumpets || other.trumpets,
            winter_holidays: self.winter_holidays || other.winter_holidays,
            carnival: self.carnival || other.carnival,
            valentines_day: self.valentines_day || other.valentines_day,
        }
    }
}
