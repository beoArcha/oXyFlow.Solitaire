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

/// The UI choice for the single "Win celebration" row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CelebrationChoice {
    Random,
    DrumRoll,
    Trumpets,
}

impl CelebrationChoice {
    pub const ALL: [Self; 3] = [Self::Random, Self::DrumRoll, Self::Trumpets];

    pub const fn from_families(families: CelebrationFamilies) -> Self {
        match (families.drum_roll, families.trumpets) {
            (true, false) => Self::DrumRoll,
            (false, true) => Self::Trumpets,
            (true, true) | (false, false) => Self::Random,
        }
    }

    pub const fn to_families(self) -> CelebrationFamilies {
        match self {
            Self::Random => CelebrationFamilies::ALL,
            Self::DrumRoll => CelebrationFamilies {
                drum_roll: true,
                trumpets: false,
            },
            Self::Trumpets => CelebrationFamilies {
                drum_roll: false,
                trumpets: true,
            },
        }
    }

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Random => "settings.celebration.random",
            Self::DrumRoll => "settings.celebration.drum_roll",
            Self::Trumpets => "settings.celebration.trumpets",
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn celebration_and_motion_settings_default_and_round_trip() {
        let old = toml::from_str::<Settings>("volume = 10");
        assert!(
            matches!(old, Ok(ref settings) if settings.celebrations == CelebrationFamilies::ALL
            && !settings.reduced_motion)
        );

        let mut settings = Settings::default();
        settings
            .celebrations
            .set(CelebrationFamily::DrumRoll, false);
        settings.reduced_motion = true;
        let saved = toml::to_string(&settings).unwrap_or_default();
        let loaded = toml::from_str::<Settings>(&saved);
        assert!(matches!(loaded, Ok(ref next) if *next == settings));
    }

    #[test]
    fn old_celebration_saves_migrate_fireworks_only_and_neither_to_random() {
        let fireworks_only = toml::from_str::<Settings>(
            "[celebrations]\nfireworks = true\ndrum_roll = false\ntrumpets = false\n",
        )
        .expect("fireworks-only save parses");
        assert_eq!(fireworks_only.celebrations, CelebrationFamilies::ALL);
        assert_eq!(
            CelebrationChoice::from_families(fireworks_only.celebrations),
            CelebrationChoice::Random
        );

        let neither =
            toml::from_str::<Settings>("[celebrations]\ndrum_roll = false\ntrumpets = false\n")
                .expect("neither-on TOML parses");
        assert_eq!(neither.celebrations, CelebrationFamilies::ALL);

        let drums_and_fireworks = toml::from_str::<Settings>(
            "[celebrations]\nfireworks = true\ndrum_roll = true\ntrumpets = false\n",
        )
        .expect("drums-plus-fireworks save parses");
        assert_eq!(
            CelebrationChoice::from_families(drums_and_fireworks.celebrations),
            CelebrationChoice::DrumRoll
        );
    }

    #[test]
    fn old_save_with_win_animation_and_unknown_fields_loads_without_failing() {
        let old_toml = "win_animation = false\nreduced_motion = true\nlegacy_unused = 42\n";
        let loaded =
            toml::from_str::<Settings>(old_toml).expect("old save with win_animation parses");
        assert!(loaded.reduced_motion);
    }
}
