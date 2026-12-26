use super::*;
use crate::audio::{AudioChannel, MusicGenre, MusicGenres, MusicPlace, SILENT};

#[test]
fn audio_levels_are_clamped() {
    let mut settings = Settings::default();
    settings.audio.master = 250;
    settings.audio.music.level = 250;
    settings.audio.game.level = 250;
    settings.audio.win.level = 250;
    settings.audio.menu.level = 250;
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
    assert!(audio.music.enabled);
    for channel in [AudioChannel::Game, AudioChannel::Win, AudioChannel::Menu] {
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
    assert!(!settings.audio.music.enabled);
    assert_eq!(settings.audio.music.level, 45);
    assert_eq!(settings.audio.master, 70);
    let missing = toml::from_str::<Settings>("volume = 70");
    assert!(
        matches!(missing, Ok(ref settings) if !settings.audio.music.enabled
        && settings.audio.music.level == 100)
    );
}

#[test]
fn a_save_from_before_genres_and_place_has_every_classic_genre_in_the_game_only() {
    let pre_catalog = toml::from_str::<Settings>("[audio]\nmaster = 60\n");
    let Ok(parsed) = pre_catalog else {
        panic!("pre-catalog audio settings parse");
    };
    assert_eq!(parsed.audio().audio.genres, MusicGenres::CLASSIC);
    assert_eq!(parsed.audio().audio.music_place, MusicPlace::InGameOnly);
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
fn genres_and_music_place_round_trip() {
    let mut settings = Settings::default();
    settings.audio.genres.set(MusicGenre::Electro, false);
    settings.audio.genres.set(MusicGenre::Pop, false);
    settings.audio.music_place = MusicPlace::Everywhere;
    settings.audio.fades_on_win = false;
    let saved = toml::to_string(&settings).unwrap_or_default();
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
        assert!(!audio.music.enabled, "{text}");
        assert_eq!(audio.music_place, MusicPlace::InGameOnly, "{text}");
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
    assert!(!audio.menu.enabled);
    assert_eq!(audio.menu.level, 100);
    assert!(audio.win.enabled);
    assert_eq!(audio.win.level, 30);
}
