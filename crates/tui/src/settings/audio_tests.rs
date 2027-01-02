use super::*;
use crate::audio::{AudioChannel, ChannelSettings, MusicGenre, MusicGenres, SILENT};

#[test]
fn audio_levels_are_clamped() {
    let mut settings = Settings::default();
    settings.audio.master = 250;
    settings.audio.game_music.level = 250;
    settings.audio.menu_music.level = 250;
    settings.audio.win_music.level = 250;
    settings.audio.effects.level = 250;
    let audio = settings.audio().audio;
    assert_eq!(audio.master, 100);
    for channel in AudioChannel::ALL {
        assert_eq!(audio.channel(channel).level, 100);
    }
}

#[test]
fn old_audio_settings_migrate_and_save_only_the_new_object() {
    let parsed = toml::from_str::<Settings>("volume = 25\ncues = false\nmusic = true");
    let Ok(old) = parsed else {
        panic!("the old settings parse");
    };
    let audio = old.audio().audio;
    assert_eq!(audio.master, 25);
    assert!(audio.game_music.enabled);
    assert!(!audio.menu_music.enabled);
    for channel in [AudioChannel::WinMusic, AudioChannel::Effects] {
        assert!(!audio.channel(channel).enabled);
    }
    for channel in AudioChannel::ALL {
        assert_eq!(audio.channel(channel).level, 100);
    }
    let saved = toml::to_string(&old).unwrap_or_default();
    let document = saved.parse::<toml::Table>();
    assert!(
        matches!(document, Ok(ref table) if table.contains_key("audio")
        && !table.contains_key("volume")
        && !table.contains_key("cues")
        && !table.contains_key("music"))
    );
    let reparsed = toml::from_str::<Settings>(&saved);
    assert!(matches!(reparsed, Ok(ref next) if next.audio() == old.audio()));
}

#[test]
fn a_partial_music_object_keeps_the_missing_object_defaults() {
    let parsed = toml::from_str::<Settings>("[audio.music]\nlevel = 45");
    let Ok(settings) = parsed else {
        panic!("partial music settings parse: {parsed:?}");
    };
    assert!(!settings.audio.game_music.enabled);
    assert_eq!(settings.audio.game_music.level, 45);
    assert!(!settings.audio.menu_music.enabled);
    assert_eq!(settings.audio.menu_music.level, 45);
    assert_eq!(settings.audio.master, 70);
    let missing = toml::from_str::<Settings>("volume = 70");
    assert!(
        matches!(missing, Ok(ref settings) if !settings.audio.game_music.enabled
        && !settings.audio.menu_music.enabled
        && settings.audio.game_music.level == 100)
    );
}

#[test]
fn a_save_from_before_genres_and_place_has_every_classic_genre_with_menu_music_off() {
    let pre_catalog = toml::from_str::<Settings>("[audio]\nmaster = 60\n");
    let Ok(parsed) = pre_catalog else {
        panic!("pre-catalog audio settings parse");
    };
    assert_eq!(parsed.audio().audio.genres, MusicGenres::CLASSIC);
    assert!(!parsed.audio().audio.menu_music.enabled);
}

#[test]
fn a_save_without_the_holiday_genre_loads_it_off_and_a_save_with_it_keeps_it() {
    let before_carols = toml::from_str::<Settings>(
        "[audio.genres]\njazz = true\npop = false\nelectro = true\ncalm = true\n",
    )
    .expect("a save from before the holiday genre");
    assert!(!before_carols.audio.genres.contains(MusicGenre::Holiday));
    assert!(before_carols.audio.genres.contains(MusicGenre::Jazz));
    assert!(!before_carols.audio.genres.contains(MusicGenre::Pop));

    let carols_only = toml::from_str::<Settings>(
        "[audio.genres]\njazz = false\npop = false\nelectro = false\ncalm = false\nholiday = true\n",
    )
    .expect("a save with only the holiday genre");
    assert_eq!(
        carols_only.audio.genres,
        MusicGenres {
            holiday: true,
            ..MusicGenres::NONE
        }
    );

    let mut settings = Settings::default();
    settings.audio.genres.set(MusicGenre::Holiday, true);
    let saved = toml::to_string(&settings).unwrap_or_default();
    let reparsed = toml::from_str::<Settings>(&saved).expect("a saved holiday genre parses");
    assert!(reparsed.audio.genres.contains(MusicGenre::Holiday));
}

#[test]
fn a_save_without_the_carnival_genre_loads_it_off_and_a_save_with_it_keeps_it() {
    let before_carnival = toml::from_str::<Settings>(
        "[audio.genres]\njazz = true\npop = false\nelectro = true\ncalm = true\nholiday = true\n",
    )
    .expect("a save from before the carnival genre");
    assert!(!before_carnival.audio.genres.contains(MusicGenre::Carnival));
    assert!(before_carnival.audio.genres.contains(MusicGenre::Holiday));
    assert!(before_carnival.audio.genres.contains(MusicGenre::Jazz));
    assert!(!before_carnival.audio.genres.contains(MusicGenre::Pop));

    let carnival_only = toml::from_str::<Settings>(
        "[audio.genres]\njazz = false\npop = false\nelectro = false\ncalm = false\nholiday = false\ncarnival = true\n",
    )
    .expect("a save with only the carnival genre");
    assert_eq!(
        carnival_only.audio.genres,
        MusicGenres {
            carnival: true,
            ..MusicGenres::NONE
        }
    );

    let mut settings = Settings::default();
    settings.audio.genres.set(MusicGenre::Carnival, true);
    let saved = toml::to_string(&settings).unwrap_or_default();
    let reparsed = toml::from_str::<Settings>(&saved).expect("a saved carnival genre parses");
    assert!(reparsed.audio.genres.contains(MusicGenre::Carnival));
}

#[test]
fn a_save_without_the_valentine_genre_loads_it_off_and_a_save_with_it_keeps_it() {
    let before_valentine = toml::from_str::<Settings>(
        "[audio.genres]\njazz = true\npop = false\nelectro = true\ncalm = true\nholiday = true\ncarnival = true\n",
    )
    .expect("a save from before the valentine genre");
    assert!(
        !before_valentine
            .audio
            .genres
            .contains(MusicGenre::Valentine)
    );
    assert!(before_valentine.audio.genres.contains(MusicGenre::Carnival));
    assert!(before_valentine.audio.genres.contains(MusicGenre::Holiday));
    assert!(before_valentine.audio.genres.contains(MusicGenre::Jazz));
    assert!(!before_valentine.audio.genres.contains(MusicGenre::Pop));

    let valentine_only = toml::from_str::<Settings>(
        "[audio.genres]\njazz = false\npop = false\nelectro = false\ncalm = false\nholiday = false\ncarnival = false\nvalentine = true\n",
    )
    .expect("a save with only the valentine genre");
    assert_eq!(
        valentine_only.audio.genres,
        MusicGenres {
            valentine: true,
            ..MusicGenres::NONE
        }
    );

    let mut settings = Settings::default();
    settings.audio.genres.set(MusicGenre::Valentine, true);
    let saved = toml::to_string(&settings).unwrap_or_default();
    let reparsed = toml::from_str::<Settings>(&saved).expect("a saved valentine genre parses");
    assert!(reparsed.audio.genres.contains(MusicGenre::Valentine));
}

#[test]
fn genres_and_fade_on_win_round_trip_and_saving_omits_music_place() {
    let mut settings = Settings::default();
    settings.audio.genres.set(MusicGenre::Electro, false);
    settings.audio.genres.set(MusicGenre::Pop, false);
    settings.audio.menu_music.enabled = false;
    settings.audio.fades_on_win = false;
    let saved = toml::to_string(&settings).unwrap_or_default();
    assert!(!saved.contains("music_place"), "{saved}");
    let reparsed = toml::from_str::<Settings>(&saved);
    assert!(matches!(reparsed, Ok(ref next) if *next == settings));
}

#[test]
fn old_genre_and_fade_saves_migrate_cleanly() {
    let pre_fade = toml::from_str::<Settings>("[audio]\nmaster = 60\n").expect("pre-fade save");
    assert!(pre_fade.audio.fades_on_win);

    let legacy = toml::from_str::<Settings>("volume = 40\ncues = true\nmusic = true\n")
        .expect("legacy save");
    assert!(legacy.audio.fades_on_win);

    let retro_only = toml::from_str::<Settings>(
        "[audio.genres]\njazz = false\npop = false\nelectro = false\ncalm = false\nretro = true\n",
    )
    .expect("retro-only TOML save");
    assert_eq!(retro_only.audio.genres, MusicGenres::CLASSIC);

    let retro_and_jazz = toml::from_str::<Settings>(
        "[audio.genres]\njazz = true\npop = false\nelectro = false\ncalm = false\nretro = true\n",
    )
    .expect("retro-plus-jazz TOML save");
    assert_eq!(
        retro_and_jazz.audio.genres,
        MusicGenres {
            jazz: true,
            pop: false,
            electro: false,
            calm: false,
            holiday: false,
            carnival: false,
            valentine: false,
        }
    );

    let none_on = toml::from_str::<Settings>(
        "[audio.genres]\njazz = false\npop = false\nelectro = false\ncalm = false\n",
    )
    .expect("empty genres TOML save");
    assert_eq!(none_on.audio.genres, MusicGenres::CLASSIC);
}

#[test]
fn a_save_without_the_switch_and_a_level_above_zero_loads_as_sound_on() {
    let parsed = toml::from_str::<Settings>("[audio]\nmaster = 60\n");
    let Ok(settings) = parsed else {
        panic!("old audio settings parse: {parsed:?}");
    };
    assert!(settings.audio.enabled);
    assert_eq!(settings.audio.master, 60);
    assert_eq!(settings.audio().audio.master, 60);
}

#[test]
fn a_save_without_the_switch_and_a_zero_level_loads_as_sound_off_at_the_level_of_that_time() {
    let parsed = toml::from_str::<Settings>("[audio]\nmaster = 0\n");
    let Ok(settings) = parsed else {
        panic!("old audio settings parse: {parsed:?}");
    };
    assert!(!settings.audio.enabled);
    assert_eq!(settings.audio.master, 70);
    assert_eq!(settings.audio().audio.master, SILENT);
}

#[test]
fn the_sound_switch_hands_over_silence_and_keeps_every_other_audio_field() {
    let mut settings = Settings::default();
    settings.audio.master = 60;
    let on = settings.audio().audio;
    settings.audio.enabled = false;
    let off = settings.audio().audio;
    assert_eq!(off.master, SILENT);
    let expected = AudioOptions {
        enabled: false,
        master: SILENT,
        ..on
    };
    assert_eq!(off, expected);
}

#[test]
fn the_switch_and_the_level_round_trip() {
    let mut settings = Settings::default();
    settings.audio.master = 45;
    settings.audio.enabled = false;
    let saved = toml::to_string(&settings).unwrap_or_default();
    let reparsed = toml::from_str::<Settings>(&saved);
    assert!(matches!(reparsed, Ok(ref next) if next.audio == settings.audio));
    assert!(matches!(reparsed, Ok(ref next) if next.audio.master == 45 && !next.audio.enabled));
}

#[test]
fn a_save_without_any_audio_keeps_the_sound_of_its_time() {
    for text in ["", "theme = \"light\"", "[audio]"] {
        let audio = toml::from_str::<Settings>(text)
            .expect("a save without audio options")
            .audio;
        assert!(audio.enabled, "{text}");
        assert_eq!(audio.master, 70, "{text}");
        assert!(!audio.game_music.enabled, "{text}");
        assert!(!audio.menu_music.enabled, "{text}");
        assert!(audio.fades_on_win, "{text}");
        for channel in AudioChannel::ALL {
            assert_eq!(audio.channel(channel).level, 100, "{text}");
        }
    }
}

#[test]
fn a_partial_channel_keeps_what_it_names_and_the_level_of_its_time() {
    let audio =
        toml::from_str::<Settings>("[audio.menu]\nenabled = false\n[audio.win]\nlevel = 30")
            .expect("partial channels")
            .audio;
    assert!(!audio.effects.enabled);
    assert_eq!(audio.effects.level, 100);
    assert!(audio.win_music.enabled);
    assert_eq!(audio.win_music.level, 30);
}

#[derive(Debug, Clone, Copy)]
struct EffectiveLevels {
    game_music: u32,
    menu_music: u32,
    win_music: u32,
    board_effects: u32,
    menu_effects: u32,
}

fn channel_eff(master_on: bool, master: u8, on: bool, level: u8, trim_pct: u8) -> u32 {
    if !master_on || !on {
        return 0;
    }
    u32::from(master.min(100)) * u32::from(level.min(100)) * u32::from(trim_pct)
}

fn after_effective(audio: AudioOptions) -> EffectiveLevels {
    let m_on = audio.enabled;
    let m = audio.master;
    EffectiveLevels {
        game_music: channel_eff(
            m_on,
            m,
            audio.game_music.enabled,
            audio.game_music.level,
            50,
        ),
        menu_music: channel_eff(
            m_on,
            m,
            audio.menu_music.enabled,
            audio.menu_music.level,
            50,
        ),
        win_music: channel_eff(m_on, m, audio.win_music.enabled, audio.win_music.level, 100),
        board_effects: channel_eff(m_on, m, audio.effects.enabled, audio.effects.level, 100),
        menu_effects: channel_eff(m_on, m, audio.effects.enabled, audio.effects.level, 50),
    }
}

fn assert_not_louder(label: &str, before: EffectiveLevels, after: EffectiveLevels) {
    for (name, old, new) in [
        ("game_music", before.game_music, after.game_music),
        ("menu_music", before.menu_music, after.menu_music),
        ("win_music", before.win_music, after.win_music),
        ("board_effects", before.board_effects, after.board_effects),
        ("menu_effects", before.menu_effects, after.menu_effects),
    ] {
        assert!(new <= old, "{label} {name}: after {new} > before {old}");
        if old == 0 {
            assert_eq!(new, 0, "{label} {name}: was off, became {new}");
        }
    }
}

#[test]
fn every_older_save_shape_is_never_louder_and_keeps_off_channels_off() {
    let cases = [
        (
            "empty",
            "",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: channel_eff(true, 70, true, 100, 100),
                board_effects: channel_eff(true, 70, true, 100, 100),
                menu_effects: channel_eff(true, 70, true, 100, 50),
            },
        ),
        (
            "legacy_all_on",
            "volume = 50\ncues = true\nmusic = true",
            EffectiveLevels {
                game_music: channel_eff(true, 50, true, 100, 50),
                menu_music: 0,
                win_music: channel_eff(true, 50, true, 100, 100),
                board_effects: channel_eff(true, 50, true, 100, 100),
                menu_effects: channel_eff(true, 50, true, 100, 100),
            },
        ),
        (
            "legacy_cues_off",
            "volume = 60\ncues = false\nmusic = true",
            EffectiveLevels {
                game_music: channel_eff(true, 60, true, 100, 50),
                menu_music: 0,
                win_music: 0,
                board_effects: 0,
                menu_effects: 0,
            },
        ),
        (
            "legacy_music_off",
            "volume = 60\ncues = true\nmusic = false",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: channel_eff(true, 60, true, 100, 100),
                board_effects: channel_eff(true, 60, true, 100, 100),
                menu_effects: channel_eff(true, 60, true, 100, 100),
            },
        ),
        (
            "pre_enabled_master_zero",
            "[audio]\nmaster = 0",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: 0,
                board_effects: 0,
                menu_effects: 0,
            },
        ),
        (
            "pre_enabled_master_60",
            "[audio]\nmaster = 60",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: channel_eff(true, 60, true, 100, 100),
                board_effects: channel_eff(true, 60, true, 100, 100),
                menu_effects: channel_eff(true, 60, true, 100, 100),
            },
        ),
        (
            "four_channels_in_game_only",
            "[audio]\nenabled = true\nmaster = 80\nmusic_place = \"in_game_only\"\n\
             [audio.music]\nenabled = true\nlevel = 40\n\
             [audio.game]\nenabled = true\nlevel = 100\n\
             [audio.win]\nenabled = true\nlevel = 100\n\
             [audio.menu]\nenabled = true\nlevel = 50",
            EffectiveLevels {
                game_music: channel_eff(true, 80, true, 40, 50),
                menu_music: 0,
                win_music: channel_eff(true, 80, true, 100, 100),
                board_effects: channel_eff(true, 80, true, 100, 100),
                menu_effects: channel_eff(true, 80, true, 50, 100),
            },
        ),
        (
            "four_channels_everywhere_t112_defaults",
            "[audio]\nenabled = true\nmaster = 80\nmusic_place = \"everywhere\"\n\
             [audio.music]\nenabled = true\nlevel = 40\n\
             [audio.game]\nenabled = true\nlevel = 100\n\
             [audio.win]\nenabled = true\nlevel = 100\n\
             [audio.menu]\nenabled = true\nlevel = 50",
            EffectiveLevels {
                game_music: channel_eff(true, 80, true, 40, 50),
                menu_music: channel_eff(true, 80, true, 40, 50),
                win_music: channel_eff(true, 80, true, 100, 100),
                board_effects: channel_eff(true, 80, true, 100, 100),
                menu_effects: channel_eff(true, 80, true, 50, 100),
            },
        ),
        (
            "menu_quieter_than_half_board",
            "[audio]\nenabled = true\nmaster = 100\n\
             [audio.game]\nenabled = true\nlevel = 80\n\
             [audio.menu]\nenabled = true\nlevel = 30",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: channel_eff(true, 100, true, 100, 100),
                board_effects: channel_eff(true, 100, true, 80, 100),
                menu_effects: channel_eff(true, 100, true, 30, 100),
            },
        ),
        (
            "board_quieter_than_menu",
            "[audio]\nenabled = true\nmaster = 100\n\
             [audio.game]\nenabled = true\nlevel = 20\n\
             [audio.menu]\nenabled = true\nlevel = 80",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: channel_eff(true, 100, true, 100, 100),
                board_effects: channel_eff(true, 100, true, 20, 100),
                menu_effects: channel_eff(true, 100, true, 80, 100),
            },
        ),
        (
            "game_off_menu_on",
            "[audio]\nenabled = true\nmaster = 100\n\
             [audio.game]\nenabled = false\nlevel = 100\n\
             [audio.menu]\nenabled = true\nlevel = 50",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: channel_eff(true, 100, true, 100, 100),
                board_effects: 0,
                menu_effects: channel_eff(true, 100, true, 50, 100),
            },
        ),
        (
            "game_on_menu_off",
            "[audio]\nenabled = true\nmaster = 100\n\
             [audio.game]\nenabled = true\nlevel = 100\n\
             [audio.menu]\nenabled = false\nlevel = 50",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: channel_eff(true, 100, true, 100, 100),
                board_effects: channel_eff(true, 100, true, 100, 100),
                menu_effects: 0,
            },
        ),
        (
            "game_zero_menu_80",
            "[audio]\nenabled = true\nmaster = 100\n\
             [audio.game]\nenabled = true\nlevel = 0\n\
             [audio.menu]\nenabled = true\nlevel = 80",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: channel_eff(true, 100, true, 100, 100),
                board_effects: 0,
                menu_effects: channel_eff(true, 100, true, 80, 100),
            },
        ),
        (
            "game_80_menu_zero",
            "[audio]\nenabled = true\nmaster = 100\n\
             [audio.game]\nenabled = true\nlevel = 80\n\
             [audio.menu]\nenabled = true\nlevel = 0",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: channel_eff(true, 100, true, 100, 100),
                board_effects: channel_eff(true, 100, true, 80, 100),
                menu_effects: 0,
            },
        ),
        (
            "part_a_in_game_only_with_menu_music_enabled",
            "[audio]\nenabled = true\nmaster = 80\nmusic_place = \"in_game_only\"\n\
             [audio.game_music]\nenabled = true\nlevel = 40\n\
             [audio.menu_music]\nenabled = true\nlevel = 35\n\
             [audio.win_music]\nenabled = true\nlevel = 90\n\
             [audio.effects]\nenabled = true\nlevel = 85",
            EffectiveLevels {
                game_music: channel_eff(true, 80, true, 40, 50),
                menu_music: 0,
                win_music: channel_eff(true, 80, true, 90, 100),
                board_effects: channel_eff(true, 80, true, 85, 100),
                menu_effects: channel_eff(true, 80, true, 85, 50),
            },
        ),
        (
            "part_a_everywhere_with_menu_music_disabled",
            "[audio]\nenabled = true\nmaster = 80\nmusic_place = \"everywhere\"\n\
             [audio.game_music]\nenabled = true\nlevel = 40\n\
             [audio.menu_music]\nenabled = false\nlevel = 35\n\
             [audio.win_music]\nenabled = true\nlevel = 90\n\
             [audio.effects]\nenabled = true\nlevel = 85",
            EffectiveLevels {
                game_music: channel_eff(true, 80, true, 40, 50),
                menu_music: 0,
                win_music: channel_eff(true, 80, true, 90, 100),
                board_effects: channel_eff(true, 80, true, 85, 100),
                menu_effects: channel_eff(true, 80, true, 85, 50),
            },
        ),
        (
            "part_a_everywhere_with_menu_music_enabled",
            "[audio]\nenabled = true\nmaster = 80\nmusic_place = \"everywhere\"\n\
             [audio.game_music]\nenabled = true\nlevel = 40\n\
             [audio.menu_music]\nenabled = true\nlevel = 35\n\
             [audio.win_music]\nenabled = true\nlevel = 90\n\
             [audio.effects]\nenabled = true\nlevel = 85",
            EffectiveLevels {
                game_music: channel_eff(true, 80, true, 40, 50),
                menu_music: channel_eff(true, 80, true, 35, 50),
                win_music: channel_eff(true, 80, true, 90, 100),
                board_effects: channel_eff(true, 80, true, 85, 100),
                menu_effects: channel_eff(true, 80, true, 85, 50),
            },
        ),
        (
            "win_off_effects_on",
            "[audio]\nenabled = true\nmaster = 90\n\
             [audio.win]\nenabled = false\nlevel = 80\n\
             [audio.game]\nenabled = true\nlevel = 100\n\
             [audio.menu]\nenabled = true\nlevel = 50",
            EffectiveLevels {
                game_music: 0,
                menu_music: 0,
                win_music: 0,
                board_effects: channel_eff(true, 90, true, 100, 100),
                menu_effects: channel_eff(true, 90, true, 50, 100),
            },
        ),
    ];
    for (label, text, before) in cases {
        let parsed = toml::from_str::<Settings>(text).expect(label);
        assert_not_louder(label, before, after_effective(parsed.audio));
    }
}

#[test]
fn part_a_in_game_only_mutes_menu_music_and_remembers_its_level() {
    let part_a = toml::from_str::<Settings>(
        "[audio]\nenabled = true\nmaster = 80\nmusic_place = \"in_game_only\"\n\
         [audio.game_music]\nenabled = true\nlevel = 40\n\
         [audio.menu_music]\nenabled = true\nlevel = 35\n\
         [audio.win_music]\nenabled = true\nlevel = 90\n\
         [audio.effects]\nenabled = true\nlevel = 85",
    )
    .expect("part a save parses");
    assert!(!part_a.audio.menu_music.enabled);
    assert_eq!(part_a.audio.menu_music.level, 35);
    assert!(part_a.audio.game_music.enabled);
    assert_eq!(part_a.audio.game_music.level, 40);
    let saved = toml::to_string(&part_a).unwrap_or_default();
    assert!(!saved.contains("music_place"), "{saved}");
}

#[test]
fn new_five_channels_round_trip_independently() {
    let mut settings = Settings::default();
    settings.audio.master = 85;
    settings.audio.game_music = ChannelSettings {
        enabled: true,
        level: 40,
    };
    settings.audio.menu_music = ChannelSettings {
        enabled: false,
        level: 25,
    };
    settings.audio.win_music = ChannelSettings {
        enabled: true,
        level: 75,
    };
    settings.audio.effects = ChannelSettings {
        enabled: true,
        level: 60,
    };
    let saved = toml::to_string(&settings).unwrap_or_default();
    let reparsed = toml::from_str::<Settings>(&saved).expect("new format parses");
    assert_eq!(reparsed.audio, settings.audio);
}

#[test]
fn old_save_without_equalizer_loads_as_flat() {
    for text in [
        "",
        "[audio]\nmaster = 70\n",
        "[audio]\nenabled = true\nmaster = 80\n[audio.game_music]\nenabled = true\nlevel = 40\n",
    ] {
        let parsed = toml::from_str::<Settings>(text).expect("old save parses");
        assert_eq!(
            parsed.audio.equalizer,
            crate::audio::EqualizerOptions::FLAT,
            "{text}"
        );
        assert_eq!(parsed.audio.equalizer.effective_bands(), [0; 5]);
    }
}

#[test]
fn equalizer_presets_and_custom_bands_round_trip_and_clamp() {
    use crate::audio::{EqualizerOptions, EqualizerPreset};

    assert_eq!(EqualizerPreset::Flat.next(), EqualizerPreset::Bass);
    assert_eq!(EqualizerPreset::Flat.previous(), EqualizerPreset::Custom);
    assert_eq!(EqualizerPreset::Custom.next(), EqualizerPreset::Flat);

    let mut settings = Settings::default();
    settings.audio.equalizer = EqualizerOptions {
        preset: EqualizerPreset::Custom,
        bands: [12, -12, 3, -4, 6],
    };
    let saved = toml::to_string(&settings).unwrap_or_default();
    let reparsed = toml::from_str::<Settings>(&saved).expect("custom EQ parses");
    assert_eq!(reparsed.audio.equalizer, settings.audio.equalizer);
    assert_eq!(
        reparsed.audio.equalizer.effective_bands(),
        [12, -12, 3, -4, 6]
    );

    let over = toml::from_str::<Settings>(
        "[audio.equalizer]\npreset = \"custom\"\nbands = [50, -50, 13, -13, 0]\n",
    )
    .expect("out-of-range EQ parses");
    assert_eq!(over.audio.equalizer.bands, [12, -12, 12, -12, 0]);
}
