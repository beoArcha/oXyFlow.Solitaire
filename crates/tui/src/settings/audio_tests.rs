use super::*;
use crate::audio::{AudioChannel, MusicGenre, MusicGenres, MusicPlace};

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
    assert_eq!(settings.audio.master, Settings::default().audio.master);
    let missing = toml::from_str::<Settings>("volume = 70");
    assert!(
        matches!(missing, Ok(ref settings) if !settings.audio.music.enabled
        && settings.audio.music.level == 100)
    );
}

#[test]
fn genres_default_to_all_and_place_defaults_to_in_game_only() {
    let settings = Settings::default();
    let audio = settings.audio().audio;
    assert_eq!(audio.genres, MusicGenres::ALL);
    assert_eq!(audio.music_place, MusicPlace::InGameOnly);

    let pre_catalog = toml::from_str::<Settings>("[audio]\nmaster = 60\n");
    let Ok(parsed) = pre_catalog else {
        panic!("pre-catalog audio settings parse");
    };
    assert_eq!(parsed.audio().audio.genres, MusicGenres::ALL);
    assert_eq!(parsed.audio().audio.music_place, MusicPlace::InGameOnly);
}

#[test]
fn genres_and_music_place_round_trip() {
    let mut settings = Settings::default();
    settings.audio.genres.set(MusicGenre::Retro, false);
    settings.audio.genres.set(MusicGenre::Pop, false);
    settings.audio.music_place = MusicPlace::Everywhere;
    let saved = toml::to_string(&settings).unwrap_or_default();
    let reparsed = toml::from_str::<Settings>(&saved);
    assert!(matches!(reparsed, Ok(ref next) if *next == settings));
}
