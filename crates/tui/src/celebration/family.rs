//! The families of win celebrations and which of them the player allows.

use serde::{Deserialize, Serialize};

/// A family of win celebrations that may be chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CelebrationFamily {
    DrumRoll,
    Trumpets,
    WinterHolidays,
}

impl CelebrationFamily {
    pub const ALL: [Self; 3] = [Self::DrumRoll, Self::Trumpets, Self::WinterHolidays];

    /// The manifest tag of the pieces of this family. A season tag stands next to the solo tag of
    /// a win piece, so season families come after the classic families in [`Self::ALL`].
    pub const fn tag(self) -> &'static str {
        match self {
            Self::DrumRoll => "drums",
            Self::Trumpets => "trumpets",
            Self::WinterHolidays => "winter",
        }
    }
}

/// The celebration families allowed for the win screen. The player chooses one family or Random,
/// which is saved as [`Self::CLASSIC`]; any other saved set loads as Random.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "CelebrationFamiliesFile")]
pub struct CelebrationFamilies {
    pub drum_roll: bool,
    pub trumpets: bool,
    pub winter_holidays: bool,
}

#[derive(Deserialize)]
#[serde(default)]
struct CelebrationFamiliesFile {
    drum_roll: bool,
    trumpets: bool,
    winter_holidays: bool,
}

impl Default for CelebrationFamiliesFile {
    fn default() -> Self {
        let CelebrationFamilies {
            drum_roll,
            trumpets,
            winter_holidays,
        } = CelebrationFamilies::CLASSIC;
        Self {
            drum_roll,
            trumpets,
            winter_holidays,
        }
    }
}

impl From<CelebrationFamiliesFile> for CelebrationFamilies {
    fn from(file: CelebrationFamiliesFile) -> Self {
        let saved = Self {
            drum_roll: file.drum_roll,
            trumpets: file.trumpets,
            winter_holidays: file.winter_holidays,
        };
        saved.single().map_or(Self::CLASSIC, Self::only)
    }
}

impl CelebrationFamilies {
    pub const NONE: Self = Self {
        drum_roll: false,
        trumpets: false,
        winter_holidays: false,
    };
    /// The families of every season.
    pub const CLASSIC: Self = Self {
        drum_roll: true,
        trumpets: true,
        winter_holidays: false,
    };

    pub const fn only(family: CelebrationFamily) -> Self {
        Self {
            drum_roll: matches!(family, CelebrationFamily::DrumRoll),
            trumpets: matches!(family, CelebrationFamily::Trumpets),
            winter_holidays: matches!(family, CelebrationFamily::WinterHolidays),
        }
    }

    /// The family of a set of one.
    pub const fn single(self) -> Option<CelebrationFamily> {
        match (self.drum_roll, self.trumpets, self.winter_holidays) {
            (true, false, false) => Some(CelebrationFamily::DrumRoll),
            (false, true, false) => Some(CelebrationFamily::Trumpets),
            (false, false, true) => Some(CelebrationFamily::WinterHolidays),
            _ => None,
        }
    }

    pub const fn contains(self, family: CelebrationFamily) -> bool {
        match family {
            CelebrationFamily::DrumRoll => self.drum_roll,
            CelebrationFamily::Trumpets => self.trumpets,
            CelebrationFamily::WinterHolidays => self.winter_holidays,
        }
    }

    pub fn set(&mut self, family: CelebrationFamily, enabled: bool) {
        match family {
            CelebrationFamily::DrumRoll => self.drum_roll = enabled,
            CelebrationFamily::Trumpets => self.trumpets = enabled,
            CelebrationFamily::WinterHolidays => self.winter_holidays = enabled,
        }
    }

    pub const fn is_empty(self) -> bool {
        !(self.drum_roll || self.trumpets || self.winter_holidays)
    }
}
