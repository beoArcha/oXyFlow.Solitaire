use serde::{Deserialize, Serialize};

/// A family of win celebrations that may be chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CelebrationFamily {
    Fireworks,
    DrumRoll,
    Trumpets,
}

impl CelebrationFamily {
    pub const ALL: [Self; 3] = [Self::Fireworks, Self::DrumRoll, Self::Trumpets];

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Fireworks => "settings.row.fireworks",
            Self::DrumRoll => "settings.row.drum_roll",
            Self::Trumpets => "settings.row.trumpets",
        }
    }
}

/// The celebration families allowed for the win screen. At least one stays enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CelebrationFamilies {
    pub fireworks: bool,
    pub drum_roll: bool,
    pub trumpets: bool,
}

impl CelebrationFamilies {
    pub const ALL: Self = Self {
        fireworks: true,
        drum_roll: true,
        trumpets: true,
    };

    pub const fn contains(self, family: CelebrationFamily) -> bool {
        match family {
            CelebrationFamily::Fireworks => self.fireworks,
            CelebrationFamily::DrumRoll => self.drum_roll,
            CelebrationFamily::Trumpets => self.trumpets,
        }
    }

    pub fn set(&mut self, family: CelebrationFamily, enabled: bool) {
        match family {
            CelebrationFamily::Fireworks => self.fireworks = enabled,
            CelebrationFamily::DrumRoll => self.drum_roll = enabled,
            CelebrationFamily::Trumpets => self.trumpets = enabled,
        }
    }

    pub const fn is_empty(self) -> bool {
        !(self.fireworks || self.drum_roll || self.trumpets)
    }

    /// Toggles one family, unless that would leave no celebration family enabled.
    pub fn toggled(mut self, family: CelebrationFamily) -> Self {
        let enabled = self.contains(family);
        if enabled {
            let mut without = self;
            without.set(family, false);
            if without.is_empty() {
                return self;
            }
        }
        self.set(family, !enabled);
        self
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
            && settings.win_animation
            && !settings.reduced_motion)
        );

        let mut settings = Settings::default();
        settings
            .celebrations
            .set(CelebrationFamily::DrumRoll, false);
        settings.win_animation = false;
        settings.reduced_motion = true;
        let saved = toml::to_string(&settings).unwrap_or_default();
        let loaded = toml::from_str::<Settings>(&saved);
        assert!(matches!(loaded, Ok(ref next) if *next == settings));
    }

    #[test]
    fn toggling_never_removes_the_last_family() {
        let mut families = CelebrationFamilies::ALL;
        families.set(CelebrationFamily::DrumRoll, false);
        families.set(CelebrationFamily::Trumpets, false);
        let unchanged = families.toggled(CelebrationFamily::Fireworks);
        assert_eq!(unchanged, families);
        assert!(unchanged.contains(CelebrationFamily::Fireworks));
        assert!(
            unchanged
                .toggled(CelebrationFamily::Trumpets)
                .contains(CelebrationFamily::Trumpets)
        );
    }
}
