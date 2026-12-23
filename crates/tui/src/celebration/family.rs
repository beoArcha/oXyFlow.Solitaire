//! The families of win celebrations and which of them the player allows.

use serde::{Deserialize, Serialize};

/// A family of win celebrations that may be chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CelebrationFamily {
    DrumRoll,
    Trumpets,
}

impl CelebrationFamily {
    pub const ALL: [Self; 2] = [Self::DrumRoll, Self::Trumpets];
}

/// The celebration families allowed for the win screen. Both on means Random; neither on loads as
/// both on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "CelebrationFamiliesFile")]
pub struct CelebrationFamilies {
    pub drum_roll: bool,
    pub trumpets: bool,
}

#[derive(Deserialize)]
#[serde(default)]
struct CelebrationFamiliesFile {
    drum_roll: bool,
    trumpets: bool,
}

impl Default for CelebrationFamiliesFile {
    fn default() -> Self {
        Self {
            drum_roll: true,
            trumpets: true,
        }
    }
}

impl From<CelebrationFamiliesFile> for CelebrationFamilies {
    fn from(file: CelebrationFamiliesFile) -> Self {
        if !file.drum_roll && !file.trumpets {
            Self::ALL
        } else {
            Self {
                drum_roll: file.drum_roll,
                trumpets: file.trumpets,
            }
        }
    }
}

impl CelebrationFamilies {
    pub const ALL: Self = Self {
        drum_roll: true,
        trumpets: true,
    };

    pub const fn contains(self, family: CelebrationFamily) -> bool {
        match family {
            CelebrationFamily::DrumRoll => self.drum_roll,
            CelebrationFamily::Trumpets => self.trumpets,
        }
    }

    pub fn set(&mut self, family: CelebrationFamily, enabled: bool) {
        match family {
            CelebrationFamily::DrumRoll => self.drum_roll = enabled,
            CelebrationFamily::Trumpets => self.trumpets = enabled,
        }
    }

    pub const fn is_empty(self) -> bool {
        !(self.drum_roll || self.trumpets)
    }
}

impl Default for CelebrationFamilies {
    fn default() -> Self {
        Self::ALL
    }
}
