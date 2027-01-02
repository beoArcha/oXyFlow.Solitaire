use serde::{Deserialize, Serialize};

use super::Settings;
use super::seasons::SEASONS;
use crate::audio::MusicGenre;
use crate::celebration::{CelebrationFamilies, CelebrationFamily};

/// The player's own choice for the "Win celebration" row outside a season.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CelebrationChoice {
    General,
    DrumRoll,
    Trumpets,
}

impl CelebrationChoice {
    pub const ALL: [Self; 3] = [Self::General, Self::DrumRoll, Self::Trumpets];

    pub const fn from_families(families: CelebrationFamilies) -> Self {
        match families.single() {
            Some(CelebrationFamily::DrumRoll) => Self::DrumRoll,
            Some(CelebrationFamily::Trumpets) => Self::Trumpets,
            Some(
                CelebrationFamily::WinterHolidays
                | CelebrationFamily::Carnival
                | CelebrationFamily::ValentinesDay,
            )
            | None => Self::General,
        }
    }

    pub const fn to_families(self) -> CelebrationFamilies {
        match self {
            Self::General => CelebrationFamilies::CLASSIC,
            Self::DrumRoll => CelebrationFamilies::only(CelebrationFamily::DrumRoll),
            Self::Trumpets => CelebrationFamilies::only(CelebrationFamily::Trumpets),
        }
    }

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::General => "settings.celebration.general",
            Self::DrumRoll => "settings.celebration.drum_roll",
            Self::Trumpets => "settings.celebration.trumpets",
        }
    }

    pub const fn description_key(self) -> &'static str {
        match self {
            Self::General => "settings.desc.celebration_general",
            Self::DrumRoll => "settings.desc.celebration_drum_roll",
            Self::Trumpets => "settings.desc.celebration_trumpets",
        }
    }
}

/// The choice for the "Win celebration" row while at least one season with wins is on.
/// Stored separately from [`Settings::celebrations`] and reset to [`Self::Season`] when the last
/// such season goes off so that multi-window merges overwrite any earlier choice.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeasonWin {
    #[default]
    Season,
    SeasonAndGeneral,
    General,
    DrumRoll,
    Trumpets,
}

impl SeasonWin {
    pub const ALL: [Self; 5] = [
        Self::Season,
        Self::SeasonAndGeneral,
        Self::General,
        Self::DrumRoll,
        Self::Trumpets,
    ];

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Season => "settings.celebration.season",
            Self::SeasonAndGeneral => "settings.celebration.season_and_general",
            Self::General => "settings.celebration.general",
            Self::DrumRoll => "settings.celebration.drum_roll",
            Self::Trumpets => "settings.celebration.trumpets",
        }
    }

    pub const fn description_key(self) -> &'static str {
        match self {
            Self::Season => "settings.desc.celebration_season",
            Self::SeasonAndGeneral => "settings.desc.celebration_season_and_general",
            Self::General => "settings.desc.celebration_general",
            Self::DrumRoll => "settings.desc.celebration_drum_roll",
            Self::Trumpets => "settings.desc.celebration_trumpets",
        }
    }
}

impl CelebrationFamily {
    /// Localization key for the name of this celebration family.
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::DrumRoll => "settings.celebration.drum_roll",
            Self::Trumpets => "settings.celebration.trumpets",
            Self::WinterHolidays => MusicGenre::Holiday.label_key(),
            Self::Carnival => MusicGenre::Carnival.label_key(),
            Self::ValentinesDay => MusicGenre::Valentine.label_key(),
        }
    }
}

/// Computes the celebration families a win draws from: `own` outside any season with wins, or
/// `season_choice` applied to `season_families` while at least one such season is on.
pub(crate) const fn resolve_win_families(
    own: CelebrationFamilies,
    season_choice: SeasonWin,
    season_families: CelebrationFamilies,
) -> CelebrationFamilies {
    if season_families.is_empty() {
        return CelebrationChoice::from_families(own).to_families();
    }
    match season_choice {
        SeasonWin::Season => season_families,
        SeasonWin::SeasonAndGeneral => season_families.union(CelebrationFamilies::CLASSIC),
        SeasonWin::General => CelebrationFamilies::CLASSIC,
        SeasonWin::DrumRoll => CelebrationFamilies::only(CelebrationFamily::DrumRoll),
        SeasonWin::Trumpets => CelebrationFamilies::only(CelebrationFamily::Trumpets),
    }
}

impl Settings {
    /// The families a win draws from, for the win itself, the samples and the player window.
    pub fn win_families(&self) -> CelebrationFamilies {
        resolve_win_families(
            self.celebrations,
            self.season_win,
            self.seasons.win_families(SEASONS),
        )
    }

    /// Whether at least one season that changes wins is on.
    pub(crate) fn has_win_season(&self) -> bool {
        !self.seasons.win_families(SEASONS).is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celebration_and_motion_settings_default_and_round_trip() {
        let old = toml::from_str::<Settings>("volume = 10");
        assert!(
            matches!(old, Ok(ref settings) if settings.celebrations == CelebrationFamilies::CLASSIC
            && settings.season_win == SeasonWin::Season
            && !settings.reduced_motion)
        );

        let mut settings = Settings::default();
        settings
            .celebrations
            .set(CelebrationFamily::DrumRoll, false);
        settings.season_win = SeasonWin::SeasonAndGeneral;
        settings.reduced_motion = true;
        let saved = toml::to_string(&settings).unwrap_or_default();
        let loaded = toml::from_str::<Settings>(&saved);
        assert!(matches!(loaded, Ok(ref next) if *next == settings));
    }

    #[test]
    fn old_celebration_saves_migrate_fireworks_only_neither_and_seasons_to_general() {
        let cases = [
            (
                "[celebrations]\nfireworks = true\ndrum_roll = false\ntrumpets = false\n",
                CelebrationChoice::General,
            ),
            (
                "[celebrations]\ndrum_roll = false\ntrumpets = false\n",
                CelebrationChoice::General,
            ),
            (
                "[celebrations]\nfireworks = true\ndrum_roll = true\ntrumpets = false\n",
                CelebrationChoice::DrumRoll,
            ),
            (
                "[celebrations]\ndrum_roll = false\ntrumpets = false\nwinter_holidays = true\n",
                CelebrationChoice::General,
            ),
            (
                "[celebrations]\ndrum_roll = false\ntrumpets = false\ncarnival = true\n",
                CelebrationChoice::General,
            ),
            (
                "[celebrations]\ndrum_roll = false\ntrumpets = true\n",
                CelebrationChoice::Trumpets,
            ),
        ];
        for (input, expected) in cases {
            let loaded = toml::from_str::<Settings>(input).expect("old celebration save parses");
            assert_eq!(
                CelebrationChoice::from_families(loaded.celebrations),
                expected,
                "{input}"
            );
            assert_eq!(loaded.celebrations, expected.to_families(), "{input}");
            assert_eq!(loaded.season_win, SeasonWin::Season, "{input}");
        }
    }

    #[test]
    fn old_save_with_win_animation_and_unknown_fields_loads_without_failing() {
        let old_toml = "win_animation = false\nreduced_motion = true\nlegacy_unused = 42\n";
        let loaded =
            toml::from_str::<Settings>(old_toml).expect("old save with win_animation parses");
        assert!(loaded.reduced_motion);
    }

    #[test]
    fn every_own_choice_and_season_choice_survives_saving() {
        for choice in CelebrationChoice::ALL {
            for season_win in SeasonWin::ALL {
                let settings = Settings {
                    celebrations: choice.to_families(),
                    season_win,
                    ..Settings::default()
                };
                let saved = toml::to_string(&settings).expect("settings are written");
                assert!(saved.contains("season_win = "), "{saved}");
                let loaded = toml::from_str::<Settings>(&saved).expect("settings are read");
                assert_eq!(
                    CelebrationChoice::from_families(loaded.celebrations),
                    choice
                );
                assert_eq!(loaded.season_win, season_win);
            }
        }
    }

    #[test]
    fn no_season_win_plays_outside_a_season_even_when_its_genre_is_on() {
        for music_on in [true, false] {
            for own in CelebrationChoice::ALL {
                let mut settings = Settings {
                    celebrations: own.to_families(),
                    season_win: SeasonWin::Season,
                    ..Settings::default()
                };
                settings.audio.game_music.enabled = music_on;
                assert_eq!(settings.win_families(), own.to_families());

                settings.audio.genres.set(MusicGenre::Holiday, true);
                settings.audio.genres.set(MusicGenre::Carnival, true);
                settings.audio.genres.set(MusicGenre::Valentine, true);
                assert_eq!(settings.win_families(), own.to_families());
            }
        }
    }

    #[test]
    fn resolve_win_families_covers_none_one_and_two_seasons_for_every_choice() {
        let winter = CelebrationFamilies::only(CelebrationFamily::WinterHolidays);
        let both = winter.union(CelebrationFamilies::only(CelebrationFamily::Carnival));
        let classic = CelebrationFamilies::CLASSIC;
        let drums = CelebrationFamilies::only(CelebrationFamily::DrumRoll);
        let trumpets = CelebrationFamilies::only(CelebrationFamily::Trumpets);

        for own in CelebrationChoice::ALL {
            for season_win in SeasonWin::ALL {
                assert_eq!(
                    resolve_win_families(own.to_families(), season_win, CelebrationFamilies::NONE),
                    own.to_families()
                );
            }
            for season_families in [winter, both] {
                assert_eq!(
                    resolve_win_families(own.to_families(), SeasonWin::Season, season_families),
                    season_families
                );
                assert_eq!(
                    resolve_win_families(
                        own.to_families(),
                        SeasonWin::SeasonAndGeneral,
                        season_families
                    ),
                    season_families.union(classic)
                );
                assert_eq!(
                    resolve_win_families(own.to_families(), SeasonWin::General, season_families),
                    classic
                );
                assert_eq!(
                    resolve_win_families(own.to_families(), SeasonWin::DrumRoll, season_families),
                    drums
                );
                assert_eq!(
                    resolve_win_families(own.to_families(), SeasonWin::Trumpets, season_families),
                    trumpets
                );
            }
        }
    }
}
