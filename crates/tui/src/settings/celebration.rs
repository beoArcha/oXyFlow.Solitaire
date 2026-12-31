use super::Settings;
use crate::audio::MusicGenre;
use crate::celebration::{CelebrationFamilies, CelebrationFamily};

/// The UI choice for the single "Win celebration" row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CelebrationChoice {
    Random,
    DrumRoll,
    Trumpets,
    WinterHolidays,
    Carnival,
}

impl CelebrationChoice {
    pub const ALL: [Self; 5] = [
        Self::Random,
        Self::DrumRoll,
        Self::Trumpets,
        Self::WinterHolidays,
        Self::Carnival,
    ];

    pub const fn from_families(families: CelebrationFamilies) -> Self {
        match families.single() {
            Some(CelebrationFamily::DrumRoll) => Self::DrumRoll,
            Some(CelebrationFamily::Trumpets) => Self::Trumpets,
            Some(CelebrationFamily::WinterHolidays) => Self::WinterHolidays,
            Some(CelebrationFamily::Carnival) => Self::Carnival,
            None => Self::Random,
        }
    }

    pub const fn to_families(self) -> CelebrationFamilies {
        match self {
            Self::Random => CelebrationFamilies::CLASSIC,
            Self::DrumRoll => CelebrationFamilies::only(CelebrationFamily::DrumRoll),
            Self::Trumpets => CelebrationFamilies::only(CelebrationFamily::Trumpets),
            Self::WinterHolidays => CelebrationFamilies::only(CelebrationFamily::WinterHolidays),
            Self::Carnival => CelebrationFamilies::only(CelebrationFamily::Carnival),
        }
    }

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Random => "settings.celebration.random",
            Self::DrumRoll => "settings.celebration.drum_roll",
            Self::Trumpets => "settings.celebration.trumpets",
            Self::WinterHolidays => MusicGenre::Holiday.label_key(),
            Self::Carnival => MusicGenre::Carnival.label_key(),
        }
    }
}

impl CelebrationFamily {
    /// The music genre that a season family follows; `None` for the classic families.
    pub const fn genre(self) -> Option<MusicGenre> {
        match self {
            Self::DrumRoll | Self::Trumpets => None,
            Self::WinterHolidays => Some(MusicGenre::Holiday),
            Self::Carnival => Some(MusicGenre::Carnival),
        }
    }
}

impl Settings {
    /// The families a win draws from: the chosen one, or those of the seasons that are on. Random
    /// takes a season family in only while its music genre is on, so that nobody meets it unasked;
    /// whether music plays at all does not matter.
    pub fn win_families(&self) -> CelebrationFamilies {
        let random =
            self.celebrations == CelebrationFamilies::CLASSIC || self.celebrations.is_empty();
        if !random {
            return self.celebrations;
        }
        let mut families = CelebrationFamilies::CLASSIC;
        for family in CelebrationFamily::ALL {
            if let Some(genre) = family.genre() {
                families.set(family, self.audio.genres.contains(genre));
            }
        }
        families
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_season_family_follows_its_genre_and_a_classic_family_none() {
        assert_eq!(CelebrationFamily::DrumRoll.genre(), None);
        assert_eq!(CelebrationFamily::Trumpets.genre(), None);
        assert_eq!(
            CelebrationFamily::WinterHolidays.genre(),
            Some(MusicGenre::Holiday)
        );
        assert_eq!(
            CelebrationFamily::Carnival.genre(),
            Some(MusicGenre::Carnival)
        );
    }

    #[test]
    fn celebration_and_motion_settings_default_and_round_trip() {
        let old = toml::from_str::<Settings>("volume = 10");
        assert!(
            matches!(old, Ok(ref settings) if settings.celebrations == CelebrationFamilies::CLASSIC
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
        assert_eq!(fireworks_only.celebrations, CelebrationFamilies::CLASSIC);
        assert_eq!(
            CelebrationChoice::from_families(fireworks_only.celebrations),
            CelebrationChoice::Random
        );

        let neither =
            toml::from_str::<Settings>("[celebrations]\ndrum_roll = false\ntrumpets = false\n")
                .expect("neither-on TOML parses");
        assert_eq!(neither.celebrations, CelebrationFamilies::CLASSIC);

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

    #[test]
    fn a_choice_survives_saving_and_an_old_save_has_no_season() {
        for choice in CelebrationChoice::ALL {
            let settings = Settings {
                celebrations: choice.to_families(),
                ..Settings::default()
            };
            let saved = toml::to_string(&settings).expect("settings are written");
            let loaded = toml::from_str::<Settings>(&saved).expect("settings are read");
            assert_eq!(
                CelebrationChoice::from_families(loaded.celebrations),
                choice
            );
        }
        let old =
            toml::from_str::<Settings>("[celebrations]\ndrum_roll = false\ntrumpets = true\n")
                .expect("a save without the seasons is read");
        assert_eq!(
            old.celebrations,
            CelebrationFamilies::only(CelebrationFamily::Trumpets)
        );
    }

    #[test]
    fn random_takes_a_season_in_only_while_its_genre_is_on() {
        for music_on in [true, false] {
            for season in CelebrationFamily::ALL {
                let Some(genre) = season.genre() else {
                    continue;
                };
                let mut settings = Settings::default();
                settings.audio.game_music.enabled = music_on;
                assert_eq!(settings.win_families(), CelebrationFamilies::CLASSIC);

                settings.audio.genres.set(genre, true);
                let mut expected = CelebrationFamilies::CLASSIC;
                expected.set(season, true);
                assert_eq!(settings.win_families(), expected, "{season:?}");
                assert_eq!(settings.celebrations, CelebrationFamilies::CLASSIC);
            }
        }
    }

    #[test]
    fn a_chosen_family_does_not_depend_on_the_genre() {
        for family in CelebrationFamily::ALL {
            let mut settings = Settings {
                celebrations: CelebrationFamilies::only(family),
                ..Settings::default()
            };
            assert_eq!(settings.win_families(), CelebrationFamilies::only(family));
            settings.audio.genres.set(MusicGenre::Holiday, true);
            settings.audio.genres.set(MusicGenre::Carnival, true);
            assert_eq!(settings.win_families(), CelebrationFamilies::only(family));
        }
    }
}
